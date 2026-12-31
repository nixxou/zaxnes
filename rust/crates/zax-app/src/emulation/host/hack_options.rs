//! The options of the built-in patch of the game being played (Rust-only, owner request): kept in
//! `emu.hack_options` as `<patch>/<option>=0|1` entries separated by `;`, only for the options the
//! player changed, and told to the core every frame.

use zax_nes::builtin_patches::HackOption;
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use super::{EmulationHost, GameView};
use crate::emulation::game_catalog::GameCatalog;

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// The options of the built-in patch of the game being played, each with whether it is on.
    #[must_use]
    pub fn hack_options(&self) -> Vec<(HackOption, bool)> {
        let Some(session) = self.session.as_ref() else {
            return Vec::new();
        };
        let core = session.core();
        let Some(patch) = core.options_patch() else {
            return Vec::new();
        };
        let stored = self.settings.get(SettingId::EmuHackOptions);
        core.hack_options()
            .iter()
            .map(|option| {
                let on = is_on_or(stored.as_text(), patch, option.key, self.option_default(option));
                (*option, on)
            })
            .collect()
    }

    /// The value of `option` where the player set it for the game: its own default, but for a
    /// hack's `smooth_scroll`, `emu.smooth_scroll_hack` alone (owner request, 2026-12-22: the
    /// hack's smooth scrolling reads the game's camera and needs nothing of the run-ahead's, so
    /// turning that one off no longer turns the hack's off).
    #[must_use]
    pub(super) fn option_default(&self, option: &HackOption) -> bool {
        if option.key == SMOOTH_SCROLL {
            return self.settings.get(SettingId::EmuSmoothScrollHack).as_bool();
        }
        option.default
    }

    /// The option bits for the options as they are (the low byte: `$500A`).
    #[must_use]
    pub fn hack_option_bits(&self) -> u16 {
        // No aid while a `.bk2` plays: its hooks would change the game it replays.
        if self.plain_for_bk2() {
            return 0;
        }
        self.hack_options()
            .iter()
            .filter(|(_, on)| *on)
            .fold(0, |bits, (option, _)| bits | (1 << (option.bit & 15)))
    }

    /// Turns option `index` of the game's patch the other way.
    pub(super) fn toggle_hack_option(&mut self, index: i32) {
        let Some(patch) = self
            .session
            .as_ref()
            .and_then(|session| session.core().options_patch())
        else {
            return;
        };
        let options = self.hack_options();
        let Some((option, on)) = usize::try_from(index)
            .ok()
            .and_then(|index| options.get(index))
        else {
            return;
        };
        let text = with_option(
            self.settings.get(SettingId::EmuHackOptions).as_text(),
            patch,
            option.key,
            !on,
        );
        self.update_settings(|model| {
            model.set(SettingId::EmuHackOptions, SettingValue::Text(text))
        });
    }
}

fn entry_key(patch: &str, key: &str) -> String {
    format!("{patch}/{key}")
}

/// The patch name of the defaults common to every hack pack (lot REWRITE-UI, owner,
/// 2026-11-18): `*/no_slowdown=1` is the default of every pack's `no_slowdown` the player did
/// not set for that pack.
const COMMON: &str = "*";

pub use zax_nes::builtin_patches::COMMON_OPTIONS;

/// The stored value of `key` of `patch`, when the player set it.
fn stored_value(stored: &str, patch: &str, key: &str) -> Option<bool> {
    let wanted = entry_key(patch, key);
    stored
        .split(';')
        .filter_map(|entry| entry.split_once('='))
        .find(|(name, _)| *name == wanted)
        .map(|(_, value)| value.trim() == "1")
}

/// The key of a hack's smooth scrolling from the game's RAM (Kirby, Former Dawn).
const SMOOTH_SCROLL: &str = "smooth_scroll";

/// Whether `option` of `patch` is on in the stored text: the player's choice for that patch,
/// else the common default of the options window, else the pack's own default.
#[cfg(test)]
fn is_on(stored: &str, patch: &str, option: &HackOption) -> bool {
    is_on_or(stored, patch, option.key, option.default)
}

/// The same with `default` standing for the pack's own default.
pub(super) fn is_on_or(stored: &str, patch: &str, key: &str, default: bool) -> bool {
    stored_value(stored, patch, key)
        .or_else(|| stored_value(stored, COMMON, common_key(key)))
        // An option repeated from pack to pack follows the options window's common default
        // first, its pack's own default only where there is none (owner, 2026-12-24).
        .or_else(|| common_default(common_key(key)))
        .unwrap_or(default)
}

/// The common default a pack option follows: its own key, but one for every game's
/// `<hero>_attacks_4_3` (owner request, 2026-12-22).
fn common_key(key: &str) -> &str {
    if key.ends_with(ATTACKS_4_3) {
        ATTACKS_4_3
    } else {
        key
    }
}

/// The common key of the games' `<hero>_attacks_4_3` options.
const ATTACKS_4_3: &str = "attacks_4_3";

/// The common defaults the desktop options window offers besides [`COMMON_OPTIONS`]
/// (owner request, 2026-12-22), with the default of the packs that have them: the attacks
/// reach the margins and asleep enemies keep their slots by default (owner, 2026-12-31).
const DESKTOP_COMMON: [(&str, bool); 3] = [
    (ATTACKS_4_3, false),
    ("margin_freeze_slotless", false),
    ("margin_reserve", true),
];

/// The default of the packs for the common option `key`; none for a key with no common default.
#[must_use]
pub fn common_default(key: &str) -> Option<bool> {
    COMMON_OPTIONS
        .iter()
        .chain(DESKTOP_COMMON.iter())
        .find(|&&(common, _)| common == key)
        .map(|&(_, default)| default)
}

/// The common default of `key` in the stored text, when one was set.
#[must_use]
pub fn common_value(stored: &str, key: &str) -> Option<bool> {
    stored_value(stored, COMMON, key)
}

/// The stored text with the common default of `key` set to `on`.
#[must_use]
pub fn with_common(stored: &str, key: &str, on: bool) -> String {
    with_option(stored, COMMON, key, on)
}

/// The stored text without any common default: each pack back to its own.
#[must_use]
pub fn without_common(stored: &str) -> String {
    let prefix = format!("{COMMON}/");
    stored
        .split(';')
        .filter(|entry| !entry.is_empty() && !entry.starts_with(&prefix))
        .collect::<Vec<_>>()
        .join(";")
}

/// The stored text with `key` of `patch` set to `on`.
pub(super) fn with_option(stored: &str, patch: &str, key: &str, on: bool) -> String {
    let wanted = entry_key(patch, key);
    let mut entries: Vec<String> = stored
        .split(';')
        .filter(|entry| !entry.is_empty())
        .filter(|entry| entry.split_once('=').is_none_or(|(name, _)| name != wanted))
        .map(str::to_owned)
        .collect();
    entries.push(format!("{wanted}={}", u8::from(on)));
    entries.join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPTION: HackOption = HackOption {
        key: "enemies",
        label: "Enemies",
        label_fr: "Ennemis",
        bit: 0,
        default: true,
    };

    #[test]
    fn options_are_stored_per_patch() {
        assert!(is_on("", "P", &OPTION), "the default");
        let stored = with_option("", "P", "enemies", false);
        assert_eq!(stored, "P/enemies=0");
        assert!(!is_on(&stored, "P", &OPTION));
        assert!(is_on(&stored, "Q", &OPTION), "another patch");
        let stored = with_option(&stored, "P", "enemies", true);
        assert_eq!(stored, "P/enemies=1");
        assert!(is_on(&stored, "P", &OPTION));
    }

    #[test]
    fn a_common_default_stands_where_the_pack_was_not_set() {
        let stored = with_common("", "enemies", false);
        assert!(!is_on(&stored, "P", &OPTION), "the common default");
        let stored = with_option(&stored, "P", "enemies", true);
        assert!(is_on(&stored, "P", &OPTION), "the pack's own choice first");
        assert!(!is_on(&stored, "Q", &OPTION));
        assert_eq!(common_value(&stored, "enemies"), Some(false));
        let stored = without_common(&stored);
        assert_eq!(stored, "P/enemies=1");
        assert!(is_on(&stored, "Q", &OPTION), "the pack's default again");
    }

    /// Every pack follows the common defaults of the options window: no pack gives a common
    /// option another default than the window shows (owner, 2026-12-22).
    #[test]
    fn packs_follow_the_common_defaults() {
        for patch in zax_nes::builtin_patches::catalogue() {
            for option in patch.options {
                if let Some(common) = common_default(common_key(option.key)) {
                    assert_eq!(
                        option.default, common,
                        "{} gives {} another default than the options window",
                        patch.name, option.key
                    );
                }
            }
        }
    }
}
