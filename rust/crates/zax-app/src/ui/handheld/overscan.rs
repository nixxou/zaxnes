//! The overscan's own screen (Rust-only, owner request), opened from a row of the options: there
//! the sides cut for the NTSC games and for the PAL ones, and the mode (Fit or Resize); from a
//! game's options its four sides ("Global": its region's) and its mode.

use zax_settings::catalogue::{self, SettingId};
use zax_settings::model::SettingsModel;
use zax_settings::values::SettingValue;

use super::pad::PadButton;
use crate::ui::text;

/// The rows from the options.
pub const GLOBAL_ROWS: [SettingId; 9] = [
    SettingId::VideoOverscanNtscTop,
    SettingId::VideoOverscanNtscBottom,
    SettingId::VideoOverscanNtscLeft,
    SettingId::VideoOverscanNtscRight,
    SettingId::VideoOverscanPalTop,
    SettingId::VideoOverscanPalBottom,
    SettingId::VideoOverscanPalLeft,
    SettingId::VideoOverscanPalRight,
    SettingId::VideoOverscanMode,
];

/// The rows from a game's options.
pub const GAME_ROWS: [SettingId; 5] = [
    SettingId::VideoOverscanTop,
    SettingId::VideoOverscanBottom,
    SettingId::VideoOverscanLeft,
    SettingId::VideoOverscanRight,
    SettingId::VideoOverscanMode,
];

/// One row of the screen (lot SCALING: a preset above each group of four sides).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The preset of four sides, which sets them at once.
    Preset([SettingId; 4]),
    /// One setting.
    Setting(SettingId),
}

use crate::overscan_preset::{GAME_SIDES, NTSC_SIDES, PAL_SIDES};

/// The entries from the options: each region's preset above its four sides, then the mode.
pub const GLOBAL_ENTRIES: [Entry; 11] = [
    Entry::Preset(NTSC_SIDES),
    Entry::Setting(GLOBAL_ROWS[0]),
    Entry::Setting(GLOBAL_ROWS[1]),
    Entry::Setting(GLOBAL_ROWS[2]),
    Entry::Setting(GLOBAL_ROWS[3]),
    Entry::Preset(PAL_SIDES),
    Entry::Setting(GLOBAL_ROWS[4]),
    Entry::Setting(GLOBAL_ROWS[5]),
    Entry::Setting(GLOBAL_ROWS[6]),
    Entry::Setting(GLOBAL_ROWS[7]),
    Entry::Setting(GLOBAL_ROWS[8]),
];

/// The entries from a game's options: the preset above the four sides, then the mode.
pub const GAME_ENTRIES: [Entry; 6] = [
    Entry::Preset(GAME_SIDES),
    Entry::Setting(GAME_ROWS[0]),
    Entry::Setting(GAME_ROWS[1]),
    Entry::Setting(GAME_ROWS[2]),
    Entry::Setting(GAME_ROWS[3]),
    Entry::Setting(GAME_ROWS[4]),
];

/// What the screen asks of the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverscanCommand {
    /// A value changed.
    Changed,
    /// Back to the options.
    Close,
}

/// The rows and the selection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverscanModel {
    /// A game's four sides rather than the NTSC and PAL ones.
    game: bool,
    selected: usize,
}

impl OverscanModel {
    /// The screen on its first row, for a game (`game`) or for the options.
    #[must_use]
    pub const fn new(game: bool) -> Self {
        Self { game, selected: 0 }
    }

    /// Whether the rows are a game's.
    #[must_use]
    pub const fn is_game(&self) -> bool {
        self.game
    }

    /// The rows.
    #[must_use]
    pub const fn rows(&self) -> &'static [Entry] {
        if self.game {
            &GAME_ENTRIES
        } else {
            &GLOBAL_ENTRIES
        }
    }

    /// The index of the selected row.
    #[must_use]
    pub const fn selected_index(&self) -> usize {
        self.selected
    }

    /// One press of a button; `step` steps an entry by one value (a preset, by one preset).
    pub fn handle(
        &mut self,
        button: PadButton,
        mut step: impl FnMut(Entry, i32),
    ) -> Option<OverscanCommand> {
        let count = self.rows().len();
        let id = self.rows()[self.selected];
        match button {
            PadButton::Up => self.selected = (self.selected + count - 1) % count,
            PadButton::Down => self.selected = (self.selected + 1) % count,
            PadButton::Left => {
                step(id, -1);
                return Some(OverscanCommand::Changed);
            }
            PadButton::Right | PadButton::A => {
                step(id, 1);
                return Some(OverscanCommand::Changed);
            }
            PadButton::B | PadButton::Menu => return Some(OverscanCommand::Close),
            _ => {}
        }
        None
    }
}

/// The values `id` takes, in order.
fn values(id: SettingId) -> Vec<i32> {
    catalogue::descriptor(id)
        .domain()
        .options()
        .unwrap_or_default()
        .iter()
        .map(|option| {
            #[allow(clippy::cast_possible_truncation)] // -1 to 32.
            let value = option.value as i32;
            value
        })
        .collect()
}

/// Steps `id` by `step` in `settings`, stopping at the first and last values.
pub fn step(id: SettingId, settings: &mut SettingsModel, step: i32) {
    let values = values(id);
    let current = settings.get(id).as_int();
    let index = values
        .iter()
        .position(|value| *value == current)
        .unwrap_or(0);
    let last = values.len().saturating_sub(1);
    let next = if step < 0 {
        index.saturating_sub(1)
    } else {
        (index + 1).min(last)
    };
    if let Some(value) = values.get(next) {
        settings.set(id, SettingValue::Enum(*value));
    }
}

/// The four values a step of `by` from the sides `values` gives on the preset list of their
/// group: the next (or previous) preset, stopping at the ends; from Custom, the first or last.
#[must_use]
pub fn stepped_preset(sides: [SettingId; 4], values: [i32; 4], by: i32) -> Option<[i32; 4]> {
    use crate::overscan_preset::{group_of, Preset};
    let (presets, _) = group_of(sides[0])?;
    let current = Preset::of(values, presets);
    let last = presets.len().checked_sub(1)?;
    let index = presets.iter().position(|(preset, _)| *preset == current);
    let next = match (index, by < 0) {
        (Some(index), true) => index.saturating_sub(1),
        (Some(index), false) => (index + 1).min(last),
        (None, true) => last,
        (None, false) => 0,
    };
    presets.get(next).map(|(_, wanted)| *wanted)
}

/// Steps the preset of `sides` by `by` in `settings`.
pub fn step_preset(sides: [SettingId; 4], settings: &mut SettingsModel, by: i32) {
    let values = sides.map(|id| settings.get(id).as_int());
    if let Some(wanted) = stepped_preset(sides, values, by) {
        for (id, value) in sides.into_iter().zip(wanted) {
            settings.set(id, SettingValue::Enum(value));
        }
    }
}

/// The label of a preset entry: the group's region beside it on the options' screen.
#[must_use]
pub fn preset_label(sides: [SettingId; 4]) -> String {
    let preset = crate::ui::strings::get("overscan.preset");
    if sides == NTSC_SIDES {
        format!("{preset} NTSC")
    } else if sides == PAL_SIDES {
        format!("{preset} PAL")
    } else {
        preset
    }
}

/// The preset `values` of `sides` show, as the screen writes it.
#[must_use]
pub fn preset_text(sides: [SettingId; 4], values: [i32; 4]) -> String {
    use crate::overscan_preset::{group_of, Preset};
    let preset = group_of(sides[0]).map_or(Preset::Custom, |(presets, _)| Preset::of(values, presets));
    crate::ui::strings::get(preset.key())
}

/// The values of `id` with their text, in order (a menu lists them).
#[must_use]
pub fn choices(id: SettingId) -> Vec<(i32, String)> {
    catalogue::descriptor(id)
        .domain()
        .options()
        .unwrap_or_default()
        .iter()
        .map(|option| {
            #[allow(clippy::cast_possible_truncation)] // -1 to 32.
            let value = option.value as i32;
            (value, text::label_of_option(&option.label))
        })
        .collect()
}

/// The label of the row `id`.
#[must_use]
pub fn label(id: SettingId) -> String {
    text::label_of(catalogue::descriptor(id))
}

/// The value of `id` in `settings` as the screen shows it.
#[must_use]
pub fn value_text(id: SettingId, settings: &SettingsModel) -> String {
    let current = f64::from(settings.get(id).as_int());
    catalogue::descriptor(id)
        .domain()
        .options()
        .unwrap_or_default()
        .iter()
        .find(|option| (option.value - current).abs() < f64::EPSILON)
        .map_or_else(String::new, |option| text::label_of_option(&option.label))
}

/// The overscan in one line, for the row of the options that opens the screen: a game's own
/// sides (top, bottom, left, right, "G" for its region's) when it has any, else the NTSC and PAL
/// ones, then the mode.
#[must_use]
pub fn summary(settings: &SettingsModel) -> String {
    let sides = |ids: &[SettingId]| {
        ids.iter()
            .map(|id| match settings.get(*id).as_int() {
                -1 => "G".to_owned(),
                pixels => pixels.to_string(),
            })
            .collect::<Vec<_>>()
            .join("/")
    };
    let mode = value_text(SettingId::VideoOverscanMode, settings);
    let own = &GAME_ROWS[..4];
    if own.iter().any(|id| settings.get(*id).as_int() >= 0) {
        format!("{} · {mode}", sides(own))
    } else {
        format!(
            "NTSC {} · PAL {} · {mode}",
            sides(&GLOBAL_ROWS[..4]),
            sides(&GLOBAL_ROWS[4..8])
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_steps_from_global_to_32_pixels_and_stops_there() {
        let mut settings = SettingsModel::new();
        let id = SettingId::VideoOverscanTop;
        assert_eq!(-1, settings.get(id).as_int(), "Global by default");
        step(id, &mut settings, -1);
        assert_eq!(-1, settings.get(id).as_int());
        step(id, &mut settings, 1);
        assert_eq!(0, settings.get(id).as_int());
        for _ in 0..40 {
            step(id, &mut settings, 1);
        }
        assert_eq!(32, settings.get(id).as_int());
        assert_eq!("32 px", value_text(id, &settings));
    }

    #[test]
    fn the_screen_steps_the_selected_row_and_goes_back_with_b() {
        let mut settings = SettingsModel::new();
        let mut model = OverscanModel::new(false);
        model.handle(PadButton::Up, |_, _| {});
        assert_eq!(
            Entry::Setting(SettingId::VideoOverscanMode),
            GLOBAL_ENTRIES[model.selected_index()]
        );
        model.handle(PadButton::Left, |entry, by| match entry {
            Entry::Setting(id) => step(id, &mut settings, by),
            Entry::Preset(sides) => step_preset(sides, &mut settings, by),
        });
        assert_eq!("Fit", value_text(SettingId::VideoOverscanMode, &settings));
        assert_eq!(
            Some(OverscanCommand::Close),
            model.handle(PadButton::B, |_, _| {})
        );
    }

    #[test]
    fn a_preset_row_sets_the_four_sides() {
        let mut settings = SettingsModel::new();
        // NTSC 8/8/0/0 is the television preset: one step on is the careful one.
        step_preset(NTSC_SIDES, &mut settings, 1);
        assert_eq!("NTSC 8/8/8/8 · PAL 0/0/0/0 · Resize", summary(&settings));
        step_preset(NTSC_SIDES, &mut settings, -1);
        step_preset(NTSC_SIDES, &mut settings, -1);
        assert_eq!("NTSC 0/0/0/0 · PAL 0/0/0/0 · Resize", summary(&settings));
        // A side set by hand: Custom, from which a step goes to the first preset.
        step(SettingId::VideoOverscanNtscTop, &mut settings, 1);
        assert_eq!(
            Some([0, 0, 0, 0]),
            stepped_preset(NTSC_SIDES, [1, 0, 0, 0], 1)
        );
        // A game's: its region's first.
        assert_eq!(Some([0, 0, 0, 0]), stepped_preset(GAME_SIDES, [-1; 4], 1));
    }

    #[test]
    fn the_summary_shows_a_games_own_sides() {
        let mut settings = SettingsModel::new();
        assert_eq!("NTSC 8/8/0/0 · PAL 0/0/0/0 · Resize", summary(&settings));
        settings.set(SettingId::VideoOverscanTop, SettingValue::Enum(8));
        assert_eq!("8/G/G/G · Resize", summary(&settings));
    }
}
