//! The colours the pads with a light (`DualShock` 4, `DualSense`) are lit in: one per player, the
//! multitap's players included, and one for a pad that plays nobody (lot CONTROLLER, owner
//! request 2026-12-02: red for player one, blue for player two, as in Time Crisis).

/// How many players have a light colour: the two of today and the multitap's two.
pub const LIGHT_PLAYERS: usize = 4;

/// The colour of each player's pad: red, blue, green, pink.
pub const DEFAULT_PLAYER_LIGHTS: [[u8; 3]; LIGHT_PLAYERS] =
    [[255, 0, 0], [0, 0, 255], [0, 255, 0], [255, 0, 160]];

/// The colour of a pad that plays nobody: white.
pub const DEFAULT_FREE_LIGHT: [u8; 3] = [255, 255, 255];

/// The colours offered where there is no colour picker (the console screen), with the key of
/// their name.
pub const LIGHT_PRESETS: [(&str, [u8; 3]); 10] = [
    ("controls.lights.red", [255, 0, 0]),
    ("controls.lights.blue", [0, 0, 255]),
    ("controls.lights.green", [0, 255, 0]),
    ("controls.lights.pink", [255, 0, 160]),
    ("controls.lights.yellow", [255, 200, 0]),
    ("controls.lights.orange", [255, 80, 0]),
    ("controls.lights.purple", [140, 0, 255]),
    ("controls.lights.cyan", [0, 255, 255]),
    ("controls.lights.white", [255, 255, 255]),
    ("controls.lights.off", [0, 0, 0]),
];

/// The key of the name of `color` when it is a preset.
#[must_use]
pub fn preset_name(color: [u8; 3]) -> Option<&'static str> {
    LIGHT_PRESETS
        .iter()
        .find(|(_, preset)| *preset == color)
        .map(|(name, _)| *name)
}

/// The preset after `color` (before it when not `forward`); the first one when `color` is
/// none of them.
#[must_use]
pub fn next_preset(color: [u8; 3], forward: bool) -> [u8; 3] {
    let count = LIGHT_PRESETS.len();
    let next = match LIGHT_PRESETS.iter().position(|(_, preset)| *preset == color) {
        None => 0,
        Some(index) if forward => (index + 1) % count,
        Some(index) => (index + count - 1) % count,
    };
    LIGHT_PRESETS[next].1
}

/// `color` as `#rrggbb`.
#[must_use]
pub fn to_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

/// The colour `#rrggbb` (the `#` may be left out).
#[must_use]
pub fn from_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_back_and_presets_cycle() {
        for (_, color) in LIGHT_PRESETS {
            assert_eq!(from_hex(&to_hex(color)), Some(color));
        }
        assert_eq!(from_hex("ff0000"), Some([255, 0, 0]));
        assert_eq!(from_hex("#ff00"), None);
        assert_eq!(from_hex("#zz0000"), None);
        assert_eq!(next_preset([255, 0, 0], true), [0, 0, 255]);
        assert_eq!(next_preset([255, 0, 0], false), [0, 0, 0]);
        assert_eq!(next_preset([1, 2, 3], true), [255, 0, 0]);
        assert_eq!(preset_name([0, 0, 255]), Some("controls.lights.blue"));
        assert_eq!(preset_name([1, 2, 3]), None);
    }
}
