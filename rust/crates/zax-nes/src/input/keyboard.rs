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

/// Lot KEYBOARDS: the Subor keyboard (Chinese "learning machines"), a PC keyboard of 13 rows of
/// 8 keys. Read as the Family BASIC keyboard is, with a half of 4 keys on `$4017` D1-D4; it
/// moves rows only while D2 is set and goes back to row 0 when D0 falls (MesenCE
/// `SuborKeyboard.h`; NintendulatorNRS `c_e_keyboard_subor.cpp` agrees on the keys, see lead
/// KB3 for where they differ).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SuborKeyboard {
    /// The keys down, bit `row * 8 + n` for key `n` of the row ([`SUBOR_ROWS`]).
    down: u128,
    row: u8,
    half: bool,
    enabled: bool,
    strobe: bool,
}

/// The Subor keyboard's rows, key 0 to 7 (NintendulatorNRS's map, PC names). Row 9 has no key:
/// its bit 4 says the keyboard has the 3 extended rows (MesenCE sets it always).
#[rustfmt::skip] // the keyboard's rows
pub const SUBOR_ROWS: [[SuborKey; 8]; 13] = {
    use SuborKey as K;
    [
        [K::Num4, K::G, K::F, K::C, K::F2, K::E, K::Num5, K::V],
        [K::Num2, K::D, K::S, K::End, K::F1, K::W, K::Num3, K::X],
        [K::Insert, K::Backspace, K::PageDown, K::Right, K::F8, K::PageUp, K::Delete, K::Home],
        [K::Num9, K::I, K::L, K::Comma, K::F5, K::O, K::Num0, K::Period],
        [K::RightBracket, K::Enter, K::Up, K::Left, K::F7, K::LeftBracket, K::Backslash, K::Down],
        [K::Q, K::CapsLock, K::Z, K::Tab, K::Escape, K::A, K::Num1, K::Ctrl],
        [K::Num7, K::Y, K::K, K::M, K::F4, K::U, K::Num8, K::J],
        [K::Minus, K::Semicolon, K::Apostrophe, K::Slash, K::F6, K::P, K::Equal, K::Shift],
        [K::T, K::H, K::N, K::Space, K::F3, K::R, K::Num6, K::B],
        [K::None, K::None, K::None, K::None, K::None, K::None, K::None, K::None],
        [K::Alt, K::Pad4, K::Pad7, K::F11, K::F12, K::Pad1, K::Pad2, K::Pad8],
        [K::PadMinus, K::PadPlus, K::PadMultiply, K::Pad9, K::F10, K::Pad5, K::PadDivide, K::NumLock],
        [K::Grave, K::Pad6, K::Pause, K::Space, K::F9, K::Pad3, K::PadDecimal, K::Pad0],
    ]
};

/// A key of the Subor keyboard.
#[allow(missing_docs)] // the keys' own names
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SuborKey {
    None,
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Pad0, Pad1, Pad2, Pad3, Pad4, Pad5, Pad6, Pad7, Pad8, Pad9,
    PadPlus, PadMinus, PadMultiply, PadDivide, PadDecimal, NumLock,
    Enter, Space, Backspace, Tab, Escape, CapsLock, Ctrl, Shift, Alt, Pause,
    Insert, Delete, Home, End, PageUp, PageDown, Up, Down, Left, Right,
    Minus, Equal, LeftBracket, RightBracket, Backslash, Semicolon, Apostrophe, Grave,
    Comma, Period, Slash,
}

impl SuborKey {
    /// The bits of the key on the keyboard (`row * 8 + n`): Space is in two rows.
    #[must_use]
    pub fn bits(self) -> u128 {
        if self == Self::None {
            return 0;
        }
        let mut bits = 0;
        for (row, keys) in SUBOR_ROWS.iter().enumerate() {
            for (column, key) in keys.iter().enumerate() {
                if *key == self {
                    bits |= 1_u128 << (row * 8 + column);
                }
            }
        }
        bits
    }
}

impl SuborKeyboard {
    /// The keys down from now on ([`SuborKey::bits`]).
    pub fn set_keys(&mut self, down: u128) {
        self.down = down;
    }

    /// The keys down.
    #[must_use]
    pub const fn keys(&self) -> u128 {
        self.down
    }

    /// A `$4016` write.
    pub fn write(&mut self, value: u8) {
        let strobe = value & 0x01 != 0;
        if self.strobe && !strobe {
            self.row = 0;
            self.half = false;
        }
        self.strobe = strobe;
        let half = value & 0x02 != 0;
        self.enabled = value & 0x04 != 0;
        if self.enabled && self.half && !half {
            self.row = (self.row + 1) % 13;
        }
        self.half = half;
    }

    /// What it answers on `$4017`: D1-D4 the keys of the half, 0 for a key down; no key while
    /// it is off.
    #[must_use]
    pub const fn read(&self) -> u8 {
        if !self.enabled {
            return 0x1E;
        }
        let first = self.row as u32 * 8 + if self.half { 4 } else { 0 };
        #[allow(clippy::cast_possible_truncation)] // 4 bits
        let mut keys = ((self.down >> first) & 0x0F) as u8;
        if self.row == 9 && self.half {
            // The extended keyboard (MesenCE: always).
            keys |= 0x01;
        }
        (!keys << 1) & 0x1E
    }
}

/// Lot KEYBOARDS: the keyboards read one key at a time, the Bit-79's and the Dongda PEC-586's
/// (NintendulatorNRS `c_e_keyboard_bit.cpp`, `c_e_keyboard_dongda.cpp`, read not copied). A
/// `$4016` write: a rise of D1 goes back to row 0, a fall of D0 back to the first key of the
/// row, a fall of D2 to the next row. Each read answers the next key of the row on D1, 1 for a
/// key down, the row's bit 7 first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialKeyboard {
    /// The keys down, bit `row * 8 + n` for bit `n` of the row.
    down: u128,
    rows: u8,
    row: u8,
    key: u8,
    last: u8,
}

/// Which serial keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerialKeyboardKind {
    /// The Bit-79's: 10 rows, read on `$4016`.
    Bit79,
    /// The Dongda PEC-586's: 13 rows, read on `$4017`.
    Pec586,
}

impl SerialKeyboard {
    /// The keyboard `kind`, no key down.
    #[must_use]
    pub const fn new(kind: SerialKeyboardKind) -> Self {
        Self {
            down: 0,
            rows: match kind {
                SerialKeyboardKind::Bit79 => 10,
                SerialKeyboardKind::Pec586 => 13,
            },
            row: 0,
            key: 0,
            last: 0,
        }
    }

    /// The keys down from now on, bit `row * 8 + n`.
    pub fn set_keys(&mut self, down: u128) {
        self.down = down;
    }

    /// The keys down.
    #[must_use]
    pub const fn keys(&self) -> u128 {
        self.down
    }

    /// A `$4016` write.
    pub fn write(&mut self, value: u8) {
        if self.last & 0x02 == 0 && value & 0x02 != 0 {
            self.row = 0;
        }
        if self.last & 0x01 != 0 && value & 0x01 == 0 {
            self.key = 0;
        }
        if self.last & 0x04 != 0 && value & 0x04 == 0 {
            self.row = (self.row + 1) % self.rows;
        }
        self.last = value;
    }

    /// A read of its port: D1 the next key of the row.
    pub fn read(&mut self) -> u8 {
        if self.row >= self.rows {
            return 0;
        }
        let bit = u32::from(self.row) * 8 + u32::from(7 - self.key);
        self.key = (self.key + 1) & 7;
        if (self.down >> bit) & 1 != 0 {
            0x02
        } else {
            0
        }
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
    fn a_subor_key_is_found_on_its_row() {
        let mut keyboard = SuborKeyboard::default();
        keyboard.set_keys(SuborKey::A.bits());
        // A: row 5, key 5 (half 1, second key: D2).
        keyboard.write(0x05);
        keyboard.write(0x04); // D0 falls: row 0
        let mut answers = Vec::new();
        for _ in 0..13 {
            keyboard.write(0x04);
            answers.push(keyboard.read());
            keyboard.write(0x06);
            answers.push(keyboard.read());
        }
        assert_eq!(0x1E & !0x04, answers[11]);
        assert_eq!(0x1E & !0x02, answers[19], "the extended rows' bit");
        assert!(answers
            .iter()
            .enumerate()
            .all(|(index, answer)| index == 11 || index == 19 || *answer == 0x1E));
        assert_eq!(2, SuborKey::Space.bits().count_ones());
    }

    #[test]
    fn a_serial_keyboard_sends_a_row_bit_7_first() {
        let mut keyboard = SerialKeyboard::new(SerialKeyboardKind::Bit79);
        // Row 2, bit 3 (the Bit-79's Z).
        keyboard.set_keys(1 << (2 * 8 + 3));
        keyboard.write(0x00);
        keyboard.write(0x02); // D1 rises: row 0
        let mut rows = Vec::new();
        for _ in 0..10 {
            keyboard.write(0x03);
            keyboard.write(0x02); // D0 falls: first key
            let row = (0..8).fold(0_u8, |row, _| (row << 1) | (keyboard.read() >> 1));
            rows.push(row);
            keyboard.write(0x06);
            keyboard.write(0x02); // D2 falls: next row
        }
        assert_eq!(vec![0, 0, 0x08, 0, 0, 0, 0, 0, 0, 0], rows);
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
