//! Lot KEYBOARDS (owner request, 2026-12-10): the Family BASIC keyboard and the Data Recorder of
//! the games made for them, plugged when such a game runs, and the tapes, kept as files of the
//! `tapes` folder of the user data (MesenCE's format: the samples, 8 a byte).

use std::path::PathBuf;

use zax_gamedb::Expansion;

use super::{EmulationHost, GameCatalog, GameView};
use crate::user_data_paths::write_atomic;

/// The extension of a tape file.
pub const TAPE_EXTENSION: &str = "tape";

/// The keyboard a game is typed on (`zax_ports::keyboards`, shared with the libretro core).
pub use zax_ports::keyboards::TypingKeyboard;

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// The keyboard devices of the game in play (LIBRETRO-PORTABLE L5: chosen in
    /// `zax_ports::keyboards::devices_of`, as the libretro core chooses them); none without a
    /// session.
    fn keyboard_devices(&self) -> zax_ports::keyboards::KeyboardDevices {
        let Some(session) = self.session.as_ref() else {
            return zax_ports::keyboards::KeyboardDevices::default();
        };
        zax_ports::keyboards::devices_of(session.core().zaxnes(), self.game_ports.crc)
    }

    /// The game's expansion device, as the game database names it (or the board's own).
    fn keyboard_expansion(&self) -> Option<Expansion> {
        self.keyboard_devices().expansion
    }

    /// Whether the game in play is one made for the Family BASIC keyboard.
    #[must_use]
    pub fn expects_family_keyboard(&self) -> bool {
        self.keyboard_expansion() == Some(Expansion::FamilyKeyboard)
    }

    /// Whether the game in play's mat is Tsukuda's Pokkun Moguraa.
    #[must_use]
    pub fn expects_moguraa(&self) -> bool {
        self.keyboard_expansion() == Some(Expansion::PokkunMoguraa)
    }

    /// Whether the game in play saves on tape: the Family BASIC keyboard's games, and those
    /// made for the Data Recorder alone (Excitebike, Wrecking Crew, Mach Rider...).
    #[must_use]
    pub fn expects_data_recorder(&self) -> bool {
        self.tape_wiring().is_some()
    }

    /// The lines of the game's tape player.
    fn tape_wiring(&self) -> Option<zax_nes::input::TapeWiring> {
        self.keyboard_devices().recorder
    }

    /// The keyboard of the game in play, if it has one.
    #[must_use]
    pub fn typing_keyboard(&self) -> Option<TypingKeyboard> {
        self.keyboard_devices().kind
    }

    /// Lot UM6578: the UM6578's PS/2 devices of the game in play, if it has some.
    #[must_use]
    pub fn um6578_ps2(&self) -> Option<zax_nes::cartridges::mappers::Um6578Ps2> {
        self.keyboard_devices().ps2
    }

    /// Subor's mouse of the game in play, if it has one, by its protocol.
    #[must_use]
    pub fn subor_mouse(&self) -> Option<zax_nes::input::SuborMouseProtocol> {
        self.keyboard_devices().subor_mouse
    }

    /// Whether the PC keyboard types on the game's keyboard now: a keyboard game, and the
    /// typing mode on (Scroll Lock switches it).
    #[must_use]
    pub fn keyboard_typing(&self) -> bool {
        self.keyboard_typing && self.typing_keyboard().is_some()
    }

    /// Switches the typing mode, and says so.
    pub fn toggle_keyboard_typing(&mut self) {
        if self.typing_keyboard().is_none() {
            return;
        }
        self.keyboard_typing = !self.keyboard_typing;
        let key = if self.keyboard_typing {
            "keyboard.typing_on"
        } else {
            "keyboard.typing_off"
        };
        self.show_notification(&crate::ui::strings::get(key), false);
    }

    /// Plugs the keyboard, the recorder and the mouse of the game in play, and gives the
    /// keyboard the keys `keys` (its own numbering: `zax_nes::input::FAMILY_KEYS`, or
    /// `SuborKey::bits`).
    pub fn drive_keyboard_devices(&mut self, keys: u128) {
        self.apply_pending_medium();
        let devices = self.keyboard_devices();
        let Some(core) = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
        else {
            return;
        };
        // NES20DB lot 10b: what the Bit-79 printed goes on at the end of the machine's
        // `printer.txt`, as the reference offers to save it.
        if let Some(printed) = core.take_bit79_printer().filter(|bytes| !bytes.is_empty()) {
            use std::io::Write;
            let folder = self
                .paths
                .root
                .join(crate::systems::SYSTEMS_FOLDER)
                .join(crate::systems::BIT79);
            let _ = std::fs::create_dir_all(&folder);
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(folder.join("printer.txt"))
            {
                let _ = file.write_all(&printed);
            }
        }
        zax_ports::keyboards::plug(core, &devices, keys);
    }

    /// The folder of the tapes of the game in play's machine (lot SYSTEMS):
    /// `systems/family-basic/tapes` (the Family BASIC Data Recorder and the games that save on
    /// tape alone), `systems/pec586/tapes`, `systems/bit79/tapes`; the `systems` folder when the
    /// game has no tape player. A tape of one machine means nothing to another.
    #[must_use]
    pub fn tapes_folder(&self) -> PathBuf {
        use crate::systems::{folder_in, Media};
        let id = match self.tape_wiring() {
            Some(zax_nes::input::TapeWiring::Family) => crate::systems::FAMILY_BASIC,
            Some(
                zax_nes::input::TapeWiring::Pec586
                | zax_nes::input::TapeWiring::Pec586Board
                | zax_nes::input::TapeWiring::Pec586BoardLarge,
            ) => crate::systems::PEC586,
            Some(zax_nes::input::TapeWiring::Bit79) => crate::systems::BIT79,
            None => return self.paths.root.join(crate::systems::SYSTEMS_FOLDER),
        };
        folder_in(&self.paths.root, id, Media::Tapes)
    }

    /// The tapes of the machine's folder, the newest first, then those left in the `tapes` folder
    /// by the builds before lot SYSTEMS, the newest first.
    #[must_use]
    pub fn tape_files(&self) -> Vec<PathBuf> {
        let own = self.tapes_folder();
        let legacy = self.paths.root.join("tapes");
        let mut files = tapes_in(&own);
        if own != legacy {
            files.extend(tapes_in(&legacy));
        }
        files
    }

    /// What the Data Recorder does, none without one.
    #[must_use]
    pub fn tape_status(&self) -> Option<zax_nes::input::TapeStatus> {
        self.session
            .as_ref()
            .and_then(|session| session.core().zaxnes())
            .and_then(zax_nes::NesCore::tape_status)
    }

    /// Plays the tape of the file `path`.
    ///
    /// # Errors
    /// The file could not be read, or the game has no Data Recorder.
    pub fn play_tape(&mut self, path: &std::path::Path) -> Result<(), String> {
        let samples = std::fs::read(path).map_err(|error| error.to_string())?;
        self.stop_tape()?;
        let core = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .ok_or_else(|| crate::ui::strings::get("keyboard.no_recorder"))?;
        if core.play_tape(&samples) {
            Ok(())
        } else {
            Err(crate::ui::strings::get("keyboard.no_recorder"))
        }
    }

    /// Records a new tape; it is written when it stops.
    ///
    /// # Errors
    /// The game has no Data Recorder, or the tape stopped could not be written.
    pub fn record_tape(&mut self) -> Result<(), String> {
        self.stop_tape()?;
        let core = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .ok_or_else(|| crate::ui::strings::get("keyboard.no_recorder"))?;
        if core.record_tape() {
            Ok(())
        } else {
            Err(crate::ui::strings::get("keyboard.no_recorder"))
        }
    }

    /// Stops the Data Recorder; a recording is written as a new tape of the folder, named after
    /// the ROM and the time, whose path is returned.
    ///
    /// # Errors
    /// The tape recorded could not be written.
    pub fn stop_tape(&mut self) -> Result<Option<PathBuf>, String> {
        let Some(samples) = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .and_then(zax_nes::NesCore::stop_tape)
        else {
            return Ok(None);
        };
        let rom = self
            .current_rom_path()
            .and_then(crate::user_data_paths::rom_file_stem)
            .unwrap_or_else(|| "tape".to_owned());
        let now = time::OffsetDateTime::now_utc();
        let name = format!(
            "{rom} {:04}-{:02}-{:02} {:02}h{:02}m{:02}s.{TAPE_EXTENSION}",
            now.year(),
            u8::from(now.month()),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
        let path = self.tapes_folder().join(name);
        write_atomic(&path, &samples).map_err(|error| error.to_string())?;
        Ok(Some(path))
    }
}

/// The tapes of `folder`, the newest first.
fn tapes_in(folder: &std::path::Path) -> Vec<PathBuf> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case(TAPE_EXTENSION))
                })
                .map(|path| {
                    let modified = std::fs::metadata(&path)
                        .and_then(|metadata| metadata.modified())
                        .unwrap_or(std::time::UNIX_EPOCH);
                    (modified, path)
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().map(|(_, path)| path).collect()
}
