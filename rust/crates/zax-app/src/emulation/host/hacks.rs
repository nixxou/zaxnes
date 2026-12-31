//! The hacks of a game (Rust-only, owner request): the ROM files a hack is made for, told by the
//! CRC of their data (kept in a cache of the user data), and the options of a built-in patch,
//! whether its game plays or not.

use std::path::Path;

use zax_nes::builtin_patches::{self, BuiltinPatch, HackOption};
use zax_settings::catalogue::{self, SettingId};
use zax_settings::values::SettingValue;

use super::hack_options::{is_on_or, with_option};
use super::{EmulationHost, GameView};
use crate::emulation::emulation_state::EmulationState;
use crate::emulation::game_catalog::GameCatalog;
use crate::persistence::hack_compat_cache::Certificate;

/// How often, in seconds, the cache of the ROM hashes is written while files are being hashed in
/// the background.
const ROM_CRCS_WRITE_INTERVAL: f64 = 2.0;

/// What the study of a ROM finds, from its data CRC `crc` and its image: a widescreen hack made
/// for it (built-in patch, or a hack pack that takes it, whole or not), or none.
#[must_use]
pub fn certificate_of(crc: u32, image: &[u8]) -> Certificate {
    if builtin_patches::widescreen_capable(crc) {
        Certificate::Fits {
            patch: builtin_patches::for_data_crc(crc).map(|patch| patch.name.to_owned()),
            whole: true,
        }
    } else if let Some((patch, applied)) = builtin_patches::pack_for(image) {
        Certificate::Fits {
            patch: Some(patch.name.to_owned()),
            whole: applied.refused.is_empty(),
        }
    } else {
        Certificate::Unfit
    }
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// The CRC-32 of the data of the ROM in `path` (iNES header excluded), read from the file
    /// only when the cache has not seen it as it is; none when it cannot be read.
    #[must_use]
    pub fn rom_data_crc(&self, path: &Path) -> Option<u32> {
        self.rom_crcs.borrow_mut().crc_of(path)
    }

    /// The CRC-32 the cache keeps for the ROM in `path`, without reading the file: none when
    /// the cache has not seen it as it is.
    #[must_use]
    pub fn known_rom_crc(&self, path: &Path) -> Option<u32> {
        self.rom_crcs.borrow_mut().known(path)
    }

    /// The hashes the cache keeps for the ROM in `path`, without reading the file (lot GAMEHASH).
    #[must_use]
    pub fn known_rom_hashes(
        &self,
        path: &Path,
    ) -> Option<crate::persistence::rom_crc_cache::RomHashes> {
        self.rom_crcs.borrow_mut().known_hashes(path)
    }

    /// Hashes in the background the ROMs of `paths` the cache has not seen as they are (lot
    /// GAMEHASH): each file is read once, and [`EmulationHost::take_rom_hashes`] gives them.
    pub fn hash_roms_in_background(&self, paths: impl IntoIterator<Item = std::path::PathBuf>) {
        let unknown: Vec<std::path::PathBuf> = {
            let mut cache = self.rom_crcs.borrow_mut();
            paths
                .into_iter()
                .filter(|path| {
                    if !crate::emulation::rom_file::is_archive(path) {
                        return cache.known_hashes(path).is_none();
                    }
                    // An archive: listed, and each of its games hashed, under its own path for
                    // one game, `<archive>/<entry>` for several.
                    match cache.known_archive_games(path) {
                        None => true,
                        Some(games) if games.len() == 1 => cache.known_hashes(path).is_none(),
                        Some(games) => games.iter().any(|entry| {
                            let member = crate::emulation::rom_file::member_path(path, entry);
                            cache.known_hashes(&member).is_none()
                        }),
                    }
                })
                .collect()
        };
        self.rom_hasher.borrow_mut().queue(unknown);
    }

    /// The ROMs hashed in the background since the last call, now in the cache (written when
    /// some were).
    pub fn take_rom_hashes(&self) -> Vec<std::path::PathBuf> {
        let done = self.rom_hasher.borrow_mut().poll();
        if done.is_empty() {
            self.write_rom_crcs_in_batches(false);
            return Vec::new();
        }
        let mut learned = Vec::new();
        {
            let mut cache = self.rom_crcs.borrow_mut();
            for (path, hashed) in done.roms {
                if let Some((stamp, hashes)) = hashed {
                    cache.store(&path, stamp, hashes);
                    learned.push(path);
                }
            }
            for (path, studied) in done.studied {
                if let Some((stamp, hashes, certificate)) = studied {
                    cache.store(&path, stamp, hashes);
                    self.keep_certificate(&path, certificate);
                    learned.push(path);
                }
            }
            for (path, listed) in done.archives {
                if let Some((stamp, games)) = listed {
                    cache.store_archive(&path, stamp, games);
                    learned.push(path);
                }
            }
        }
        self.write_rom_crcs_in_batches(!learned.is_empty());
        learned
    }

    /// The cache of the background hashes, written in batches: a folder of thousands of ROMs
    /// would otherwise rewrite the whole file on the interface's thread at every frame that
    /// brings a result. Written every [`ROM_CRCS_WRITE_INTERVAL`] seconds while hashing, and as
    /// soon as the hashing is over.
    pub(super) fn write_rom_crcs_in_batches(&self, learned: bool) {
        // Never while a game plays: the file waits for the list (owner request).
        if self.game_in_play() {
            if learned && self.rom_crcs_unsaved_since.get().is_none() {
                self.rom_crcs_unsaved_since.set(Some(self.elapsed));
            }
            return;
        }
        let since = match self.rom_crcs_unsaved_since.get() {
            Some(since) => since,
            None if learned => {
                self.rom_crcs_unsaved_since.set(Some(self.elapsed));
                self.elapsed
            }
            None => return,
        };
        let busy = self.rom_hasher.borrow().is_busy();
        if !busy || self.elapsed - since >= ROM_CRCS_WRITE_INTERVAL {
            self.rom_crcs_unsaved_since.set(None);
            self.rom_crcs.borrow_mut().save_in_background();
        }
    }

    /// Whether a game is loading or running: the background hashing waits and its cache is not
    /// written meanwhile. A game paused under a menu or the ROM list is not: the list goes on
    /// learning its games there (owner request).
    pub(super) fn game_in_play(&self) -> bool {
        self.loading || self.state == EmulationState::Running
    }

    /// The games of the archive in `path`, as the background listed them while it is as it was
    /// then; none while it was not listed (lot GAMEHASH).
    #[must_use]
    pub fn known_archive_games(&self, path: &Path) -> Option<Vec<String>> {
        self.rom_crcs.borrow_mut().known_archive_games(path)
    }

    /// Writes the cache of the ROM CRCs when it learned something.
    pub fn save_rom_crcs(&self) {
        let written = self.rom_crcs.borrow_mut().save();
        if let Err(error) = written {
            self.log(&format!("the ROM CRC cache could not be written: {error}"));
        }
    }

    /// What the study of the ROM in `path` found, while the file is as it was then; none when
    /// it was not studied as it is (the list of the ROMs reads no file).
    #[must_use]
    pub fn rom_certificate(&self, path: &Path) -> Option<Certificate> {
        self.hack_compat.borrow_mut().certificate(path)
    }

    /// Studies the ROM in `path`, whose image is `image`: whether a widescreen hack fits it, by
    /// the CRC of its data or by the signatures of a hack pack. What it finds is kept, with the
    /// CRC, for the list of the ROMs; gives the CRC.
    pub fn certify_rom(&self, path: &Path, image: &[u8]) -> u32 {
        let crc = self.rom_crcs.borrow_mut().hashes_for(path, image).data_crc;
        // While the background hashes, its batches write the file; else it is written now.
        if self.rom_hasher.borrow().is_busy() || self.game_in_play() {
            if self.rom_crcs_unsaved_since.get().is_none() {
                self.rom_crcs_unsaved_since.set(Some(self.elapsed));
            }
        } else {
            self.save_rom_crcs();
        }
        self.keep_certificate(path, certificate_of(crc, image));
        crc
    }

    /// Keeps what the study of the ROM in `path` found, and writes the study cache.
    fn keep_certificate(&self, path: &Path, certificate: Certificate) {
        let mut cache = self.hack_compat.borrow_mut();
        cache.certify(path, certificate);
        if let Err(error) = cache.save() {
            self.log(&format!(
                "the hack study cache could not be written: {error}"
            ));
        }
    }

    /// Studies the ROM in `path` in the background, as [`Self::certify_rom`] does it: its file is
    /// read on a thread, not the interface's, and the result comes back with
    /// [`Self::take_rom_hashes`] (owner request: a game deep in a solid 7z took a while).
    pub fn study_rom_in_background(&self, path: &Path) {
        self.rom_hasher.borrow_mut().study(path.to_path_buf());
    }

    /// Whether the built-in patch of a ROM applies when it loads: the patches are allowed and
    /// the widescreen of the game is on (owner request: off, the game starts as it was made).
    #[must_use]
    pub fn builtin_patches_wanted(&self) -> bool {
        !self.widescreen_held_off()
            && self.settings.get(SettingId::EmuBuiltinPatches).as_bool()
            && self.settings.get(SettingId::VideoWidescreen).as_int() != 0
    }

    /// Holds the widescreen off, or lets it go back to what the settings say, without writing
    /// them (owner request: the portrait screen is too narrow for it). The game in play switches
    /// at once when its hack pack carries its states across, as for a change of the settings.
    pub fn set_widescreen_held_off(&mut self, held: bool) {
        if held != self.widescreen_held_off {
            self.widescreen_held_off = held;
            self.follow_patch_switch();
        }
    }

    /// Whether the widescreen is held off ([`Self::set_widescreen_held_off`]), or the machine
    /// kept plain for a `.bk2` ([`Self::plain_for_bk2`]).
    #[must_use]
    pub fn widescreen_held_off(&self) -> bool {
        self.widescreen_held_off || self.plain_for_bk2()
    }

    /// Whether a BizHawk `.bk2` is being set up or played on the NesHawk engine: the machine is
    /// then the one the movie was recorded on — no built-in patch, no aid, no widescreen margin,
    /// so no widescreen extension at all (lot NESHAWK-HACKS). Before that lot NesHawk ignored them
    /// all; a game with its widescreen on would otherwise load patched and the movie part at once.
    /// Over as soon as the movie stops; the patch comes back with the next load.
    #[must_use]
    pub fn plain_for_bk2(&self) -> bool {
        self.bk2_loading
            || self.session.as_ref().is_some_and(|session| {
                session.has_movie()
                    && session.core().kind() == zax_core_api::EngineKind::NesHawk
                    && self
                        .movie_file
                        .as_deref()
                        .is_some_and(super::bk2_movies::is_bk2)
            })
    }

    /// Whether the advanced mode of the game's widescreen is on (its patch, when the patch is an
    /// advanced one, applies only then).
    #[must_use]
    pub fn advanced_patches_wanted(&self) -> bool {
        self.settings
            .get(SettingId::VideoWidescreenAdvanced)
            .as_bool()
    }

    /// Whether `patch` applies to its ROM when it loads, as the game's hacks are set.
    #[must_use]
    pub fn patch_applies(&self, patch: &BuiltinPatch) -> bool {
        self.builtin_patches_wanted() && (!patch.advanced || self.advanced_patches_wanted())
    }

    /// The built-in patch forced on the game in play (another version of the game a patch is
    /// made for), when it is.
    #[must_use]
    pub fn forced_patch(&self) -> Option<&'static BuiltinPatch> {
        zax_nes::builtin_patches::by_name(self.settings.get(SettingId::EmuForcedPatch).as_text())
    }

    /// Forces `patch` on the ROM in `rom` (an option of that game), its widescreen on (Auto)
    /// unless it already is.
    pub fn force_patch(&mut self, rom: &str, patch: &str) {
        let mut options = self.game_options(rom);
        options.retain(|(id, _)| *id != SettingId::EmuForcedPatch);
        options.push((SettingId::EmuForcedPatch, SettingValue::from(patch)));
        let on = options
            .iter()
            .any(|(id, value)| *id == SettingId::VideoWidescreen && value.as_int() != 0);
        if !on {
            options.retain(|(id, _)| *id != SettingId::VideoWidescreen);
            options.push((SettingId::VideoWidescreen, SettingValue::Enum(1)));
        }
        self.log(&format!("{patch} forced on {rom}"));
        self.set_game_options(rom, options);
    }

    /// Turns the widescreen of the game in play on (the automatic ratio, unless it already has
    /// one) or off, as an option of that game.
    pub(super) fn set_game_widescreen(&mut self, on: bool) {
        let Some(rom) = self.game_options_rom.clone() else {
            return;
        };
        let current = self.settings.get(SettingId::VideoWidescreen).as_int();
        if (current != 0) == on {
            return;
        }
        let mut options = self.game_options(&rom);
        options.retain(|(id, _)| *id != SettingId::VideoWidescreen);
        let mut global = self.settings.clone();
        global.clear_session_layer();
        global.clear_game_values();
        let wanted = SettingValue::Enum(i32::from(on));
        if global.get(SettingId::VideoWidescreen) != wanted {
            options.push((SettingId::VideoWidescreen, wanted));
        }
        self.set_game_options(&rom, options);
    }

    /// Turns the advanced mode of the widescreen of the game in play on or off.
    pub(super) fn set_game_advanced(&mut self, on: bool) {
        let Some(rom) = self.game_options_rom.clone() else {
            return;
        };
        let mut options = self.game_options(&rom);
        options.retain(|(id, _)| *id != SettingId::VideoWidescreenAdvanced);
        // The game keeps a value of its own only where it is not the default.
        let value = SettingValue::Bool(on);
        if &value != catalogue::descriptor(SettingId::VideoWidescreenAdvanced).default_value() {
            options.push((SettingId::VideoWidescreenAdvanced, value));
        }
        self.set_game_options(&rom, options);
    }

    /// The options of `patch`, each with whether it is on.
    #[must_use]
    pub fn patch_options(&self, patch: &BuiltinPatch) -> Vec<(HackOption, bool)> {
        let stored = self.settings.get(SettingId::EmuHackOptions);
        patch
            .options
            .iter()
            .map(|option| {
                let on = is_on_or(stored.as_text(), patch.name, option.key, self.option_default(option));
                (*option, on)
            })
            .collect()
    }

    /// The options of `patch` as a game with no choice of its own has them: the options window's
    /// common defaults, else the pack's own (the widescreen at one press puts them back so,
    /// owner 2026-12-31).
    #[must_use]
    pub fn default_patch_options(&self, patch: &BuiltinPatch) -> Vec<(HackOption, bool)> {
        let stored = self.settings.get(SettingId::EmuHackOptions);
        patch
            .options
            .iter()
            .map(|option| {
                // No patch is called "": only the common defaults and the pack's are read.
                let on = is_on_or(stored.as_text(), "", option.key, self.option_default(option));
                (*option, on)
            })
            .collect()
    }

    /// Turns option `key` of `patch` on or off; it is told to the core at the next frame when
    /// that game plays.
    pub fn set_patch_option(&mut self, patch: &BuiltinPatch, key: &str, on: bool) {
        let text = with_option(
            self.settings.get(SettingId::EmuHackOptions).as_text(),
            patch.name,
            key,
            on,
        );
        self.update_settings(|model| {
            model.set(SettingId::EmuHackOptions, SettingValue::Text(text))
        });
    }
}
