//! Lot KEYBOARDS (owner request, 2026-12-10): the Family BASIC keyboard on the Famicom's
//! expansion port.
//!
//! References (read, not copied): MesenCE `FamilyBasicKeyboard.h`, FCEUX `input/fkb.cpp`. The
//! keyboard is 9 rows of 2 halves of 4 keys (a 10th row has none). A `$4016` write selects:
//! D0 set goes back to row 0, D1 is the half, and a fall of D1 moves to the next row (from the
//! 10th back to the first); D2 turns the keyboard on. `$4017` answers the 4 keys of the half on
//! D1-D4, 0 for a key down, and nothing while the keyboard is off.

/// The keys, in the keyboard's order: row by row, the 4 keys of half 0, then those of half 1.
/// A key's number is its place here.
#[rustfmt::skip] // the keyboard's rows
pub const FAMILY_KEYS: [FamilyKey; 72] = {
    use FamilyKey as K;
    [
        K::F8, K::Return, K::LeftBracket, K::RightBracket,
        K::Kana, K::RightShift, K::Yen, K::Stop,
        K::F7, K::At, K::Colon, K::Semicolon,
        K::Underscore, K::Slash, K::Minus, K::Caret,
        K::F6, K::O, K::L, K::K,
        K::Period, K::Comma, K::P, K::Num0,
        K::F5, K::I, K::U, K::J,
        K::M, K::N, K::Num9, K::Num8,
        K::F4, K::Y, K::G, K::H,
        K::B, K::V, K::Num7, K::Num6,
        K::F3, K::T, K::R, K::D,
        K::F, K::C, K::Num5, K::Num4,
        K::F2, K::W, K::S, K::A,
        K::X, K::Z, K::E, K::Num3,
        K::F1, K::Escape, K::Q, K::Ctrl,
        K::LeftShift, K::Grph, K::Num1, K::Num2,
        K::ClrHome, K::Up, K::Right, K::Left,
        K::Down, K::Space, K::Del, K::Ins,
    ]
};

/// A key of the Family BASIC keyboard.
#[allow(missing_docs)] // the keys' own names
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FamilyKey {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
    F1, F2, F3, F4, F5, F6, F7, F8,
    Return, Space, Del, Ins, Escape, Ctrl, LeftShift, RightShift, Grph, Kana, Stop, ClrHome,
    Up, Down, Left, Right,
    LeftBracket, RightBracket, At, Colon, Semicolon, Underscore, Slash, Minus, Caret, Yen,
    Period, Comma,
}

impl FamilyKey {
    /// The key's number on the keyboard ([`FAMILY_KEYS`]).
    #[must_use]
    pub fn number(self) -> usize {
        FAMILY_KEYS
            .iter()
            .position(|key| *key == self)
            .unwrap_or_default()
    }
}

/// The Family BASIC keyboard: the keys down, as the host gives them, and where the game's scan
/// is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FamilyKeyboard {
    /// The keys down, bit `n` for key number `n`.
    down: u128,
    row: u8,
    half: bool,
    enabled: bool,
}

impl FamilyKeyboard {
    /// The keys down from now on, bit `n` for key number `n` ([`FAMILY_KEYS`]).
    pub fn set_keys(&mut self, down: u128) {
        self.down = down;
    }

    /// The keys down.
    #[must_use]
    pub const fn keys(&self) -> u128 {
        self.down
    }

    /// A `$4016` write (MesenCE: the row moves whatever D2 is; FCEUX moves it only while D2 is
    /// set, lead KB1).
    pub fn write(&mut self, value: u8) {
        let half = value & 0x02 != 0;
        if self.half && !half {
            // "Incrementing the row from the (keyless) 10th row will cause it to wrap back to
            // the first row" (nesdev, as MesenCE quotes it).
            self.row = (self.row + 1) % 10;
        }
        self.half = half;
        if value & 0x01 != 0 {
            self.row = 0;
        }
        self.enabled = value & 0x04 != 0;
    }

    /// What it answers on `$4017`: D1-D4 the keys of the half, 0 for a key down; nothing while
    /// it is off.
    #[must_use]
    pub const fn read(&self) -> u8 {
        if !self.enabled {
            return 0;
        }
        if self.row >= 9 {
            return 0x1E;
        }
        let first = self.row as u32 * 8 + if self.half { 4 } else { 0 };
        // The 4 keys of the half, the first on D1.
        #[allow(clippy::cast_possible_truncation)] // 4 bits
        let keys = ((self.down >> first) & 0x0F) as u8;
        (!keys << 1) & 0x1E
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(keys: &[FamilyKey]) -> FamilyKeyboard {
        let mut keyboard = FamilyKeyboard::default();
        keyboard.set_keys(
            keys.iter()
                .fold(0, |down, key| down | (1_u128 << key.number())),
        );
        keyboard
    }

    #[test]
    fn every_key_has_its_own_place() {
        for (number, key) in FAMILY_KEYS.iter().enumerate() {
            assert_eq!(number, key.number(), "{key:?}");
        }
    }

    #[test]
    fn a_scan_finds_a_key_in_its_row_and_half() {
        // A: row 6, half 0, fourth key (D4). Z: row 6, half 1, second key (D2).
        let mut keyboard = press(&[FamilyKey::A, FamilyKey::Z]);
        assert_eq!(0, keyboard.read(), "off");
        keyboard.write(0x05); // row 0, keyboard on
        let mut answers = Vec::new();
        for _ in 0..10 {
            keyboard.write(0x04); // half 0
            answers.push(keyboard.read());
            keyboard.write(0x06); // half 1
            answers.push(keyboard.read());
        }
        keyboard.write(0x04);
        assert_eq!(0x1E & !0x10, answers[12], "A on D4");
        assert_eq!(0x1E & !0x04, answers[13], "Z on D2");
        assert!(answers
            .iter()
            .enumerate()
            .all(|(index, answer)| index == 12 || index == 13 || *answer == 0x1E));
        // After the 10th row, back to the first: the scan above moved 10 rows.
        assert_eq!(0x1E, keyboard.read());
    }
}
