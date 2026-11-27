//! The overscan presets (Rust-only, lot SCALING, owner request of 2026-11-27): a choice above
//! the four sides of a region (or of a game) that fills them at once. Nothing more is stored: the
//! preset shown is read back from the four values, and editing one of them by hand makes it
//! Custom. The per-region and per-game sides stay the only source of truth.

use zax_settings::catalogue::SettingId;

/// A preset, or the four sides set by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// A game's sides follow its region's ("Global", -1 each): only for a game.
    Global,
    /// Nothing cut: the 240 lines of the picture.
    None,
    /// What an NTSC television hid of the picture's height: 8 lines at the top and at the
    /// bottom, 224 left (FCEUX's default, Zaxnes's NTSC default).
    Television,
    /// A careful television: 8 pixels off each side, the columns where scrolling games show
    /// their garbage too.
    Safe,
    /// Any other four values.
    Custom,
}

/// The presets offered for a region's sides, with their values (top, bottom, left, right).
pub const REGION_PRESETS: [(Preset, [i32; 4]); 3] = [
    (Preset::None, [0, 0, 0, 0]),
    (Preset::Television, [8, 8, 0, 0]),
    (Preset::Safe, [8, 8, 8, 8]),
];

/// The presets offered for a game's own sides: its region's first.
pub const GAME_PRESETS: [(Preset, [i32; 4]); 4] = [
    (Preset::Global, [-1, -1, -1, -1]),
    REGION_PRESETS[0],
    REGION_PRESETS[1],
    REGION_PRESETS[2],
];

/// The four sides of each group, top, bottom, left, right.
pub const NTSC_SIDES: [SettingId; 4] = [
    SettingId::VideoOverscanNtscTop,
    SettingId::VideoOverscanNtscBottom,
    SettingId::VideoOverscanNtscLeft,
    SettingId::VideoOverscanNtscRight,
];

/// The PAL games' sides.
pub const PAL_SIDES: [SettingId; 4] = [
    SettingId::VideoOverscanPalTop,
    SettingId::VideoOverscanPalBottom,
    SettingId::VideoOverscanPalLeft,
    SettingId::VideoOverscanPalRight,
];

/// A game's own sides.
pub const GAME_SIDES: [SettingId; 4] = [
    SettingId::VideoOverscanTop,
    SettingId::VideoOverscanBottom,
    SettingId::VideoOverscanLeft,
    SettingId::VideoOverscanRight,
];

impl Preset {
    /// The preset `sides` match among `presets`, Custom when none.
    #[must_use]
    pub fn of(sides: [i32; 4], presets: &[(Self, [i32; 4])]) -> Self {
        presets
            .iter()
            .find(|(_, values)| *values == sides)
            .map_or(Self::Custom, |(preset, _)| *preset)
    }

    /// The key of the preset's name in the string tables.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Global => "overscan.preset.global",
            Self::None => "overscan.preset.none",
            Self::Television => "overscan.preset.television",
            Self::Safe => "overscan.preset.safe",
            Self::Custom => "overscan.preset.custom",
        }
    }
}

/// The presets and the sides of the group a side belongs to, `None` for another setting.
#[must_use]
pub fn group_of(id: SettingId) -> Option<(&'static [(Preset, [i32; 4])], [SettingId; 4])> {
    if NTSC_SIDES.contains(&id) {
        Some((&REGION_PRESETS, NTSC_SIDES))
    } else if PAL_SIDES.contains(&id) {
        Some((&REGION_PRESETS, PAL_SIDES))
    } else if GAME_SIDES.contains(&id) {
        Some((&GAME_PRESETS, GAME_SIDES))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_is_read_back_from_the_sides() {
        assert_eq!(Preset::Television, Preset::of([8, 8, 0, 0], &REGION_PRESETS));
        assert_eq!(Preset::None, Preset::of([0, 0, 0, 0], &REGION_PRESETS));
        assert_eq!(Preset::Custom, Preset::of([8, 4, 0, 0], &REGION_PRESETS));
        assert_eq!(Preset::Global, Preset::of([-1; 4], &GAME_PRESETS));
        assert_eq!(Preset::Custom, Preset::of([-1; 4], &REGION_PRESETS));
    }

    #[test]
    fn every_side_has_its_group() {
        let (presets, sides) = group_of(SettingId::VideoOverscanPalLeft).unwrap();
        assert_eq!(PAL_SIDES, sides);
        assert_eq!(3, presets.len());
        assert_eq!(GAME_SIDES, group_of(SettingId::VideoOverscanTop).unwrap().1);
        assert!(group_of(SettingId::VideoOverscanMode).is_none());
    }

    #[test]
    fn the_defaults_are_the_presets_they_look_like() {
        // NTSC 8-8-0-0 and PAL 0-0-0-0 by default (table.rs).
        let model = zax_settings::model::SettingsModel::default();
        let values = |sides: [SettingId; 4]| sides.map(|id| model.get(id).as_int());
        assert_eq!(Preset::Television, Preset::of(values(NTSC_SIDES), &REGION_PRESETS));
        assert_eq!(Preset::None, Preset::of(values(PAL_SIDES), &REGION_PRESETS));
        assert_eq!(Preset::Global, Preset::of(values(GAME_SIDES), &GAME_PRESETS));
    }
}
