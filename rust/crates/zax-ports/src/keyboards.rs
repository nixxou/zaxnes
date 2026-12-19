//! Lot KEYBOARDS (owner request, 2026-12-10): the PC keyboard as the Family BASIC keyboard.
//!
//! A letter is the letter the PC key prints (an AZERTY keyboard's A types A); the other keys
//! go by their place, the Famicom's JIS layout laid on a US one: `@` and `[` right of P, `:`
//! and `]` right of `;`, `^` and `Yen` right of `-`, `_` left of the right Shift (the ISO key
//! left of Z, or End). GRPH is the left Alt, KANA the right Alt, STOP Pause or End, CLR HOME
//! Home, DEL Backspace or Delete, INS Insert.
//!
//! LIBRETRO-PORTABLE L5: moved from the application (`zax-app/src/input/family_keyboard.rs`)
//! so that the libretro core types on the same keyboards: which keyboard, tape player and mouse
//! a game has ([`devices_of`]), plugging them ([`plug`]), and the PC keys as each keyboard's
//! keys ([`keys_down_of`]), read from a [`KeyboardDevice`] the host gives.

use zax_gamedb::Expansion;
use zax_nes::cartridges::mappers::Um6578Ps2;
use zax_nes::input::{FamilyKey, SerialKeyboardKind, SuborKey, SuborMouseProtocol, TapeWiring};
use zax_nes::NesCore;

pub use crate::keys::Key;

/// The keyboard a game is typed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypingKeyboard {
    /// The Family BASIC keyboard.
    Family,
    /// The Subor keyboard.
    Subor,
    /// The Dongda PEC-586 keyboard.
    Pec586,
    /// Lot UM6578: the UM6578's PS/2 keyboard (PC set-1 scan codes).
    Um6578,
    /// Lot MAPPERS-R: a Yuxing computer's keyboard (mapper 169), a 14 x 8 matrix the board reads.
    Yuxing,
    /// NES20DB lot 10b: the Bit-79's own keyboard, 10 rows read serially on `$4016` D1.
    Bit79,
    /// NES20DB lot 10c: the Doctor PC Jr.'s PS/2 keyboard (PC set-1 scan codes, sent as set 2).
    DrPcJr,
}

/// The PC keyboard the keys are read from: which keys are held, and the letter a key prints.
pub trait KeyboardDevice {
    /// Whether the key of code `key_code` ([`Key::code`]) is held.
    fn is_down(&self, key_code: i32) -> bool;

    /// The letter `key` prints in the keyboard's layout, upper case (an AZERTY keyboard's `Q`
    /// position prints `A`); by default the position's QWERTY letter.
    fn printed_letter(&self, key: Key) -> Option<char> {
        key.qwerty_letter()
    }
}

/// The keyboard devices of a game: its expansion device (the game database's, or the board's
/// own), its keyboard, its tape player, its Subor mouse and its UM6578 PS/2 devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyboardDevices {
    pub expansion: Option<Expansion>,
    pub kind: Option<TypingKeyboard>,
    pub recorder: Option<TapeWiring>,
    pub subor_mouse: Option<SuborMouseProtocol>,
    pub ps2: Option<Um6578Ps2>,
}

/// The keyboard devices of the game `nes` plays (none without the Zaxnes core), whose image's
/// data CRC is `crc`: as the application's host has always chosen them (lot KEYBOARDS, UM6578,
/// NES20DB 8 and 10).
#[must_use]
pub fn devices_of(nes: Option<&NesCore>, crc: Option<u32>) -> KeyboardDevices {
    let board_tape = nes.and_then(NesCore::board_tape_wiring);
    let expansion = if board_tape.is_some() {
        Some(Expansion::Pec586Keyboard)
    } else if nes
        .and_then(NesCore::cartridge)
        .is_some_and(|cartridge| cartridge.mapper_number() == 365)
    {
        // NES20DB lot 8: the Asder PC-95 (mapper 365) reads the Family BASIC keyboard through
        // its own `$4906`.
        Some(Expansion::FamilyKeyboard)
    } else {
        crc.map(zax_gamedb::expansion)
    };
    let is = |test: fn(&NesCore) -> bool| nes.is_some_and(test);
    let bit79 = is(NesCore::is_bit79);
    let sb2000 = is(NesCore::is_sb2000);
    let kind = if is(NesCore::has_yuxing_keyboard) {
        Some(TypingKeyboard::Yuxing)
    } else if is(NesCore::is_bbk) {
        // NES20DB step 8: the BBK computers read the Subor keyboard (NintendulatorNRS
        // `INPUT_BBK_KBD_MOUSE`).
        Some(TypingKeyboard::Subor)
    } else if sb2000 {
        Some(TypingKeyboard::Um6578)
    } else if bit79 {
        Some(TypingKeyboard::Bit79)
    } else if is(NesCore::is_drpcjr) {
        Some(TypingKeyboard::DrPcJr)
    } else {
        match expansion {
            Some(Expansion::FamilyKeyboard) => Some(TypingKeyboard::Family),
            Some(
                Expansion::SuborKeyboard | Expansion::SuborMouse3x8 | Expansion::SuborMouse24,
            ) => Some(TypingKeyboard::Subor),
            Some(Expansion::Pec586Keyboard) => Some(TypingKeyboard::Pec586),
            Some(Expansion::Um6578Keyboard) => Some(TypingKeyboard::Um6578),
            _ => None,
        }
    };
    // NES20DB lot 10b: the Bit-79's tape port is the machine's own.
    let recorder = if bit79 {
        Some(TapeWiring::Bit79)
    } else {
        match expansion {
            Some(Expansion::FamilyKeyboard | Expansion::DataRecorder) => Some(TapeWiring::Family),
            Some(Expansion::Pec586Keyboard) if board_tape.is_some() => board_tape,
            Some(Expansion::Pec586Keyboard) => Some(TapeWiring::Pec586),
            _ => None,
        }
    };
    let subor_mouse = match expansion {
        Some(Expansion::SuborMouse3x8) => Some(SuborMouseProtocol::Bytes3x8),
        Some(Expansion::SuborMouse24) => Some(SuborMouseProtocol::Bits24),
        _ => None,
    };
    // The SB-2000's keyboard and mouse come with the machine, whatever the database says.
    let ps2 = if sb2000 {
        Some(Um6578Ps2::KeyboardAndMouse)
    } else {
        match expansion {
            Some(Expansion::Um6578Mouse) => Some(Um6578Ps2::Mouse),
            Some(Expansion::Um6578Keyboard) => Some(Um6578Ps2::KeyboardAndMouse),
            _ => None,
        }
    };
    KeyboardDevices {
        expansion,
        kind,
        recorder,
        subor_mouse,
        ps2,
    }
}

/// Plugs the keyboard, the tape player and the mice of `devices` into `nes`, and gives the
/// keyboard the keys `keys` (its own numbering, [`keys_down_of`]).
pub fn plug(nes: &mut NesCore, devices: &KeyboardDevices, keys: u128) {
    let kind = devices.kind;
    nes.plug_keyboard_devices(kind == Some(TypingKeyboard::Family), devices.recorder);
    nes.set_um6578_ps2(devices.ps2);
    match kind {
        Some(TypingKeyboard::Um6578) => nes.set_um6578_keys(keys),
        Some(TypingKeyboard::Yuxing) => nes.set_yuxing_keys(keys),
        Some(TypingKeyboard::DrPcJr) => nes.set_drpcjr_keys(keys),
        _ => {}
    }
    let ports = nes.input_ports_mut();
    ports.set_subor_keyboard(kind == Some(TypingKeyboard::Subor));
    ports.set_subor_mouse(devices.subor_mouse);
    ports.set_serial_keyboard(match kind {
        Some(TypingKeyboard::Pec586) => Some(SerialKeyboardKind::Pec586),
        Some(TypingKeyboard::Bit79) => Some(SerialKeyboardKind::Bit79),
        _ => None,
    });
    match kind {
        Some(TypingKeyboard::Family) => ports.set_family_keys(keys),
        Some(TypingKeyboard::Subor) => ports.set_subor_keys(keys),
        Some(TypingKeyboard::Pec586 | TypingKeyboard::Bit79) => ports.set_serial_keys(keys),
        Some(TypingKeyboard::Um6578 | TypingKeyboard::Yuxing | TypingKeyboard::DrPcJr) | None => {}
    }
}

/// Lot UM6578: the PC keys as the UM6578's PS/2 keyboard sends them, by their set-1 scan code
/// below `$80` (`NintendulatorNRS` sends DirectInput codes, which are set 1, without their
/// extended bit: the arrows are the keypad's).
#[rustfmt::skip]
pub const SET1_CODES: &[(Key, u8)] = &[
    (Key::Escape, 0x01), (Key::Number1, 0x02), (Key::Number2, 0x03), (Key::Number3, 0x04),
    (Key::Number4, 0x05), (Key::Number5, 0x06), (Key::Number6, 0x07), (Key::Number7, 0x08),
    (Key::Number8, 0x09), (Key::Number9, 0x0A), (Key::Number0, 0x0B), (Key::Minus, 0x0C),
    (Key::Equal, 0x0D), (Key::Backspace, 0x0E), (Key::Tab, 0x0F), (Key::Q, 0x10), (Key::W, 0x11),
    (Key::E, 0x12), (Key::R, 0x13), (Key::T, 0x14), (Key::Y, 0x15), (Key::U, 0x16), (Key::I, 0x17),
    (Key::O, 0x18), (Key::P, 0x19), (Key::LeftBracket, 0x1A), (Key::RightBracket, 0x1B),
    (Key::Enter, 0x1C), (Key::KeypadEnter, 0x1C), (Key::ControlLeft, 0x1D),
    (Key::ControlRight, 0x1D), (Key::A, 0x1E), (Key::S, 0x1F), (Key::D, 0x20), (Key::F, 0x21),
    (Key::G, 0x22), (Key::H, 0x23), (Key::J, 0x24), (Key::K, 0x25), (Key::L, 0x26),
    (Key::Semicolon, 0x27), (Key::Apostrophe, 0x28), (Key::GraveAccent, 0x29),
    (Key::ShiftLeft, 0x2A), (Key::BackSlash, 0x2B), (Key::Z, 0x2C), (Key::X, 0x2D), (Key::C, 0x2E),
    (Key::V, 0x2F), (Key::B, 0x30), (Key::N, 0x31), (Key::M, 0x32), (Key::Comma, 0x33),
    (Key::Period, 0x34), (Key::Slash, 0x35), (Key::KeypadDivide, 0x35), (Key::ShiftRight, 0x36),
    (Key::KeypadMultiply, 0x37), (Key::AltLeft, 0x38), (Key::AltRight, 0x38), (Key::Space, 0x39),
    (Key::CapsLock, 0x3A), (Key::F1, 0x3B), (Key::F2, 0x3C), (Key::F3, 0x3D), (Key::F4, 0x3E),
    (Key::F5, 0x3F), (Key::F6, 0x40), (Key::F7, 0x41), (Key::F8, 0x42), (Key::F9, 0x43),
    (Key::F10, 0x44), (Key::NumLock, 0x45), (Key::Keypad7, 0x47), (Key::Home, 0x47),
    (Key::Keypad8, 0x48), (Key::Up, 0x48), (Key::Keypad9, 0x49), (Key::PageUp, 0x49),
    (Key::KeypadSubtract, 0x4A), (Key::Keypad4, 0x4B), (Key::Left, 0x4B), (Key::Keypad5, 0x4C),
    (Key::Keypad6, 0x4D), (Key::Right, 0x4D), (Key::KeypadAdd, 0x4E), (Key::Keypad1, 0x4F),
    (Key::End, 0x4F), (Key::Keypad2, 0x50), (Key::Down, 0x50), (Key::Keypad3, 0x51),
    (Key::PageDown, 0x51), (Key::Keypad0, 0x52), (Key::Insert, 0x52), (Key::KeypadDecimal, 0x53),
    (Key::Delete, 0x53), (Key::World2, 0x56), (Key::F11, 0x57), (Key::F12, 0x58),
];

/// The keys that do not go by the letter they print, with the Famicom key each one is.
pub const PLACED_KEYS: &[(Key, FamilyKey)] = &[
    (Key::Number0, FamilyKey::Num0),
    (Key::Number1, FamilyKey::Num1),
    (Key::Number2, FamilyKey::Num2),
    (Key::Number3, FamilyKey::Num3),
    (Key::Number4, FamilyKey::Num4),
    (Key::Number5, FamilyKey::Num5),
    (Key::Number6, FamilyKey::Num6),
    (Key::Number7, FamilyKey::Num7),
    (Key::Number8, FamilyKey::Num8),
    (Key::Number9, FamilyKey::Num9),
    (Key::Keypad0, FamilyKey::Num0),
    (Key::Keypad1, FamilyKey::Num1),
    (Key::Keypad2, FamilyKey::Num2),
    (Key::Keypad3, FamilyKey::Num3),
    (Key::Keypad4, FamilyKey::Num4),
    (Key::Keypad5, FamilyKey::Num5),
    (Key::Keypad6, FamilyKey::Num6),
    (Key::Keypad7, FamilyKey::Num7),
    (Key::Keypad8, FamilyKey::Num8),
    (Key::Keypad9, FamilyKey::Num9),
    (Key::F1, FamilyKey::F1),
    (Key::F2, FamilyKey::F2),
    (Key::F3, FamilyKey::F3),
    (Key::F4, FamilyKey::F4),
    (Key::F5, FamilyKey::F5),
    (Key::F6, FamilyKey::F6),
    (Key::F7, FamilyKey::F7),
    (Key::F8, FamilyKey::F8),
    (Key::Enter, FamilyKey::Return),
    (Key::KeypadEnter, FamilyKey::Return),
    (Key::Space, FamilyKey::Space),
    (Key::Backspace, FamilyKey::Del),
    (Key::Delete, FamilyKey::Del),
    (Key::Insert, FamilyKey::Ins),
    (Key::Escape, FamilyKey::Escape),
    (Key::ControlLeft, FamilyKey::Ctrl),
    (Key::ControlRight, FamilyKey::Ctrl),
    (Key::ShiftLeft, FamilyKey::LeftShift),
    (Key::ShiftRight, FamilyKey::RightShift),
    (Key::AltLeft, FamilyKey::Grph),
    (Key::AltRight, FamilyKey::Kana),
    (Key::Pause, FamilyKey::Stop),
    (Key::End, FamilyKey::Stop),
    (Key::Home, FamilyKey::ClrHome),
    (Key::Up, FamilyKey::Up),
    (Key::Down, FamilyKey::Down),
    (Key::Left, FamilyKey::Left),
    (Key::Right, FamilyKey::Right),
    (Key::Minus, FamilyKey::Minus),
    (Key::KeypadSubtract, FamilyKey::Minus),
    (Key::Equal, FamilyKey::Caret),
    (Key::BackSlash, FamilyKey::Yen),
    (Key::LeftBracket, FamilyKey::At),
    (Key::RightBracket, FamilyKey::LeftBracket),
    (Key::Semicolon, FamilyKey::Semicolon),
    (Key::Apostrophe, FamilyKey::Colon),
    (Key::GraveAccent, FamilyKey::RightBracket),
    (Key::Comma, FamilyKey::Comma),
    (Key::Period, FamilyKey::Period),
    (Key::KeypadDecimal, FamilyKey::Period),
    (Key::Slash, FamilyKey::Slash),
    (Key::KeypadDivide, FamilyKey::Slash),
    (Key::World1, FamilyKey::Underscore),
];

/// The Famicom key of a letter.
fn letter_key(letter: char) -> Option<FamilyKey> {
    use FamilyKey as K;
    const LETTERS: [FamilyKey; 26] = [
        K::A,
        K::B,
        K::C,
        K::D,
        K::E,
        K::F,
        K::G,
        K::H,
        K::I,
        K::J,
        K::K,
        K::L,
        K::M,
        K::N,
        K::O,
        K::P,
        K::Q,
        K::R,
        K::S,
        K::T,
        K::U,
        K::V,
        K::W,
        K::X,
        K::Y,
        K::Z,
    ];
    let index = u32::from(letter.to_ascii_uppercase()).checked_sub(u32::from('A'))?;
    LETTERS.get(usize::try_from(index).ok()?).copied()
}

/// The Famicom key the PC key `key` is, none for a key of no use to it.
#[must_use]
pub fn family_key(key: Key, keyboard: &dyn KeyboardDevice) -> Option<FamilyKey> {
    if let Some(letter) = keyboard.printed_letter(key) {
        return letter_key(letter);
    }
    PLACED_KEYS
        .iter()
        .find(|(own, _)| *own == key)
        .map(|(_, family)| *family)
}

/// The Famicom keys the PC keys held make, bit `n` for key number `n`.
#[must_use]
pub fn keys_down(keyboard: &dyn KeyboardDevice) -> u128 {
    Key::ALL
        .iter()
        .filter(|key| keyboard.is_down(key.code()))
        .filter_map(|key| family_key(*key, keyboard))
        .fold(0, |down, key| down | (1_u128 << key.number()))
}

/// Lot KEYBOARDS: the PC keys of the Subor keyboard, a PC keyboard itself: each key is its own
/// (a letter, the one it prints).
const SUBOR_PLACED: &[(Key, SuborKey)] = &[
    (Key::Number0, SuborKey::Num0),
    (Key::Number1, SuborKey::Num1),
    (Key::Number2, SuborKey::Num2),
    (Key::Number3, SuborKey::Num3),
    (Key::Number4, SuborKey::Num4),
    (Key::Number5, SuborKey::Num5),
    (Key::Number6, SuborKey::Num6),
    (Key::Number7, SuborKey::Num7),
    (Key::Number8, SuborKey::Num8),
    (Key::Number9, SuborKey::Num9),
    (Key::Keypad0, SuborKey::Pad0),
    (Key::Keypad1, SuborKey::Pad1),
    (Key::Keypad2, SuborKey::Pad2),
    (Key::Keypad3, SuborKey::Pad3),
    (Key::Keypad4, SuborKey::Pad4),
    (Key::Keypad5, SuborKey::Pad5),
    (Key::Keypad6, SuborKey::Pad6),
    (Key::Keypad7, SuborKey::Pad7),
    (Key::Keypad8, SuborKey::Pad8),
    (Key::Keypad9, SuborKey::Pad9),
    (Key::KeypadAdd, SuborKey::PadPlus),
    (Key::KeypadSubtract, SuborKey::PadMinus),
    (Key::KeypadMultiply, SuborKey::PadMultiply),
    (Key::KeypadDivide, SuborKey::PadDivide),
    (Key::KeypadDecimal, SuborKey::PadDecimal),
    (Key::KeypadEnter, SuborKey::Enter),
    (Key::NumLock, SuborKey::NumLock),
    (Key::F1, SuborKey::F1),
    (Key::F2, SuborKey::F2),
    (Key::F3, SuborKey::F3),
    (Key::F4, SuborKey::F4),
    (Key::F5, SuborKey::F5),
    (Key::F6, SuborKey::F6),
    (Key::F7, SuborKey::F7),
    (Key::F8, SuborKey::F8),
    (Key::F9, SuborKey::F9),
    (Key::F10, SuborKey::F10),
    (Key::F11, SuborKey::F11),
    (Key::F12, SuborKey::F12),
    (Key::Enter, SuborKey::Enter),
    (Key::Space, SuborKey::Space),
    (Key::Backspace, SuborKey::Backspace),
    (Key::Tab, SuborKey::Tab),
    (Key::Escape, SuborKey::Escape),
    (Key::CapsLock, SuborKey::CapsLock),
    (Key::ControlLeft, SuborKey::Ctrl),
    (Key::ControlRight, SuborKey::Ctrl),
    (Key::ShiftLeft, SuborKey::Shift),
    (Key::ShiftRight, SuborKey::Shift),
    (Key::AltLeft, SuborKey::Alt),
    (Key::AltRight, SuborKey::Alt),
    (Key::Pause, SuborKey::Pause),
    (Key::Insert, SuborKey::Insert),
    (Key::Delete, SuborKey::Delete),
    (Key::Home, SuborKey::Home),
    (Key::End, SuborKey::End),
    (Key::PageUp, SuborKey::PageUp),
    (Key::PageDown, SuborKey::PageDown),
    (Key::Up, SuborKey::Up),
    (Key::Down, SuborKey::Down),
    (Key::Left, SuborKey::Left),
    (Key::Right, SuborKey::Right),
    (Key::Minus, SuborKey::Minus),
    (Key::Equal, SuborKey::Equal),
    (Key::LeftBracket, SuborKey::LeftBracket),
    (Key::RightBracket, SuborKey::RightBracket),
    (Key::BackSlash, SuborKey::Backslash),
    (Key::Semicolon, SuborKey::Semicolon),
    (Key::Apostrophe, SuborKey::Apostrophe),
    (Key::GraveAccent, SuborKey::Grave),
    (Key::Comma, SuborKey::Comma),
    (Key::Period, SuborKey::Period),
    (Key::Slash, SuborKey::Slash),
];

/// The Subor key of a letter.
fn subor_letter(letter: char) -> Option<SuborKey> {
    use SuborKey as K;
    const LETTERS: [SuborKey; 26] = [
        K::A,
        K::B,
        K::C,
        K::D,
        K::E,
        K::F,
        K::G,
        K::H,
        K::I,
        K::J,
        K::K,
        K::L,
        K::M,
        K::N,
        K::O,
        K::P,
        K::Q,
        K::R,
        K::S,
        K::T,
        K::U,
        K::V,
        K::W,
        K::X,
        K::Y,
        K::Z,
    ];
    let index = u32::from(letter.to_ascii_uppercase()).checked_sub(u32::from('A'))?;
    LETTERS.get(usize::try_from(index).ok()?).copied()
}

/// The Subor key the PC key `key` is, none for a key it has not.
#[must_use]
pub fn subor_key(key: Key, keyboard: &dyn KeyboardDevice) -> Option<SuborKey> {
    if let Some(letter) = keyboard.printed_letter(key) {
        return subor_letter(letter);
    }
    SUBOR_PLACED
        .iter()
        .find(|(own, _)| *own == key)
        .map(|(_, subor)| *subor)
}

/// The rows of the serial keyboards, bit 0 to 7, as NintendulatorNRS maps the PC's keys
/// (`c_e_keyboard_dongda.cpp`, `c_e_keyboard_bit.cpp`; a letter is matched by what the key
/// prints). `None`: no key there.
type SerialRow = [Option<Key>; 8];

/// The Dongda PEC-586's 13 rows.
#[rustfmt::skip]
const PEC586_ROWS: [SerialRow; 13] = {
    use Key as K;
    [
        [Some(K::Escape), Some(K::Space), Some(K::AltLeft), Some(K::CapsLock), Some(K::ControlLeft), Some(K::GraveAccent), Some(K::Tab), Some(K::ShiftLeft)],
        [Some(K::F6), Some(K::F7), Some(K::F5), Some(K::F4), Some(K::F8), Some(K::F2), Some(K::F1), Some(K::F3)],
        [Some(K::Equal), Some(K::Keypad0), Some(K::Period), Some(K::A), Some(K::Enter), Some(K::Number1), Some(K::Q), Some(K::Z)],
        [None, Some(K::Keypad3), Some(K::Keypad6), Some(K::S), Some(K::Keypad9), Some(K::Number2), Some(K::W), Some(K::X)],
        [Some(K::Slash), Some(K::Keypad2), Some(K::Keypad5), Some(K::D), Some(K::Keypad8), Some(K::Number3), Some(K::E), Some(K::C)],
        [Some(K::Pause), Some(K::Keypad1), Some(K::Keypad4), Some(K::F), Some(K::Keypad7), Some(K::Number4), Some(K::R), Some(K::V)],
        [Some(K::Backspace), Some(K::BackSlash), Some(K::KeypadEnter), Some(K::G), Some(K::RightBracket), Some(K::Number5), Some(K::T), Some(K::B)],
        [Some(K::Number9), Some(K::Period), Some(K::L), Some(K::K), Some(K::O), Some(K::Number8), Some(K::I), Some(K::Comma)],
        [Some(K::Number0), Some(K::Slash), Some(K::Semicolon), Some(K::J), Some(K::P), Some(K::Number7), Some(K::U), Some(K::M)],
        [Some(K::Minus), Some(K::Minus), Some(K::Apostrophe), Some(K::H), Some(K::LeftBracket), Some(K::Number6), Some(K::Y), Some(K::N)],
        [Some(K::F11), Some(K::F12), Some(K::F10), None, Some(K::Minus), Some(K::F9), None, None],
        [Some(K::Up), Some(K::Right), Some(K::Down), Some(K::PageDown), Some(K::Left), Some(K::KeypadMultiply), Some(K::KeypadSubtract), Some(K::KeypadAdd)],
        [Some(K::Insert), Some(K::Keypad1), Some(K::PageUp), Some(K::Home), Some(K::Delete), Some(K::End), Some(K::KeypadDivide), Some(K::NumLock)],
    ]
};

/// The Bit-79's 10 rows.
#[rustfmt::skip]
pub const BIT79_ROWS: [SerialRow; 10] = {
    use Key as K;
    [
        [None, Some(K::Space), None, Some(K::Up), Some(K::Left), None, None, None],
        [Some(K::Comma), Some(K::Period), None, None, None, Some(K::Slash), None, Some(K::ShiftRight)],
        [Some(K::M), Some(K::N), Some(K::X), Some(K::Z), Some(K::ShiftLeft), Some(K::B), Some(K::V), Some(K::C)],
        [Some(K::K), Some(K::L), None, None, None, Some(K::Semicolon), Some(K::Apostrophe), Some(K::Enter)],
        [Some(K::J), Some(K::H), Some(K::S), Some(K::A), Some(K::ControlLeft), Some(K::G), Some(K::F), Some(K::D)],
        [Some(K::U), Some(K::Y), Some(K::W), Some(K::Q), Some(K::Tab), Some(K::T), Some(K::R), Some(K::E)],
        [Some(K::I), Some(K::O), None, None, None, Some(K::P), Some(K::LeftBracket), Some(K::RightBracket)],
        [Some(K::Number7), Some(K::Number6), Some(K::Number2), Some(K::Number1), Some(K::GraveAccent), Some(K::Number5), Some(K::Number4), Some(K::Number3)],
        [Some(K::Number8), Some(K::Number9), None, None, None, Some(K::Number0), Some(K::Minus), Some(K::Equal)],
        [Some(K::Backspace), Some(K::BackSlash), None, None, None, Some(K::Down), None, Some(K::Right)],
    ]
};

/// Whether the PC key `pc`, held, is the key `wanted` of a serial keyboard's grid: a letter by
/// what it prints, every other key by its place.
fn same_key(pc: Key, wanted: Key, keyboard: &dyn KeyboardDevice) -> bool {
    // The grid names a letter by its QWERTY place: its key code is the letter's ASCII.
    let own = u8::try_from(wanted as i32)
        .ok()
        .filter(u8::is_ascii_uppercase)
        .map(char::from);
    match (keyboard.printed_letter(pc), own) {
        (Some(letter), Some(own)) => letter.eq_ignore_ascii_case(&own),
        (None, None) => pc == wanted,
        _ => false,
    }
}

/// Lot MAPPERS-R: a Yuxing computer's keyboard, 14 rows of 8 keys as the board reads them
/// (`NintendulatorNRS` `mapper169.cpp` `keyMap`, by `DirectInput` key); bit `row * 8 + column`.
#[rustfmt::skip]
const YUXING_ROWS: [SerialRow; 14] = {
    use Key as K;
    [
        [Some(K::Escape), Some(K::F9), Some(K::Number7), Some(K::R), Some(K::A), None, None, Some(K::ShiftLeft)],
        [None, Some(K::KeypadEnter), None, Some(K::KeypadMultiply), Some(K::KeypadDivide), Some(K::Up), Some(K::Backspace), Some(K::F12)],
        [None, None, None, Some(K::KeypadAdd), Some(K::NumLock), Some(K::Left), Some(K::Down), Some(K::Right)],
        [None, Some(K::Keypad7), Some(K::Keypad8), Some(K::KeypadSubtract), Some(K::Keypad9), Some(K::F11), Some(K::End), Some(K::PageDown)],
        [Some(K::F8), Some(K::Number6), Some(K::E), Some(K::RightBracket), Some(K::L), Some(K::Z), Some(K::N), Some(K::Space)],
        [Some(K::F7), Some(K::Number5), Some(K::W), Some(K::LeftBracket), Some(K::K), Some(K::Delete), Some(K::B), Some(K::Slash)],
        [Some(K::F6), Some(K::Number4), Some(K::Q), Some(K::P), Some(K::J), Some(K::BackSlash), Some(K::V), Some(K::Period)],
        [Some(K::F5), Some(K::Number3), Some(K::Equal), Some(K::O), Some(K::H), Some(K::Apostrophe), Some(K::C), Some(K::Comma)],
        [Some(K::F4), Some(K::Number2), Some(K::Minus), Some(K::I), Some(K::G), Some(K::Semicolon), Some(K::X), Some(K::M)],
        [Some(K::F3), Some(K::Number1), Some(K::Number0), Some(K::U), Some(K::F), Some(K::CapsLock), Some(K::SuperLeft), None],
        [Some(K::F2), Some(K::GraveAccent), Some(K::Number9), Some(K::Y), Some(K::D), Some(K::ControlLeft), Some(K::AltLeft), Some(K::ScrollLock)],
        [Some(K::F1), Some(K::Enter), Some(K::Number8), Some(K::T), Some(K::S), None, Some(K::SuperRight), Some(K::Menu)],
        [Some(K::KeypadDecimal), Some(K::F10), Some(K::Keypad4), Some(K::Keypad6), Some(K::Keypad5), Some(K::Insert), Some(K::Home), Some(K::PageUp)],
        [None, Some(K::Keypad0), Some(K::Keypad1), Some(K::Keypad3), Some(K::Keypad2), Some(K::PrintScreen), Some(K::Tab), Some(K::Pause)],
    ]
};

/// The bits of a serial keyboard's grid `rows` the PC keys held make.
pub fn serial_keys_down(rows: &[SerialRow], keyboard: &dyn KeyboardDevice) -> u128 {
    let held: Vec<Key> = Key::ALL
        .iter()
        .copied()
        .filter(|key| keyboard.is_down(key.code()))
        .collect();
    let mut down = 0;
    for (row, keys) in rows.iter().enumerate() {
        for (bit, key) in keys.iter().enumerate() {
            if let Some(key) = key {
                // The right Shift and Control are the left ones.
                let also = match key {
                    Key::ShiftLeft => Some(Key::ShiftRight),
                    Key::ControlLeft => Some(Key::ControlRight),
                    _ => None,
                };
                if held
                    .iter()
                    .any(|pc| same_key(*pc, *key, keyboard) || Some(*pc) == also)
                {
                    down |= 1_u128 << (row * 8 + bit);
                }
            }
        }
    }
    down
}

/// The keys of the keyboard `kind` the PC keys held make, in that keyboard's numbering.
#[must_use]
pub fn keys_down_of(kind: TypingKeyboard, keyboard: &dyn KeyboardDevice) -> u128 {
    match kind {
        TypingKeyboard::Um6578 | TypingKeyboard::DrPcJr => SET1_CODES
            .iter()
            .filter(|(key, _)| keyboard.is_down(key.code()))
            .fold(0, |down, (_, code)| down | (1u128 << code)),
        TypingKeyboard::Family => keys_down(keyboard),
        TypingKeyboard::Pec586 => serial_keys_down(&PEC586_ROWS, keyboard),
        TypingKeyboard::Bit79 => serial_keys_down(&BIT79_ROWS, keyboard),
        TypingKeyboard::Yuxing => serial_keys_down(&YUXING_ROWS, keyboard),
        TypingKeyboard::Subor => Key::ALL
            .iter()
            .filter(|key| keyboard.is_down(key.code()))
            .filter_map(|key| subor_key(*key, keyboard))
            .fold(0, |down, key| down | key.bits()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A keyboard with the keys `down` held.
    struct Held(Vec<Key>);

    impl KeyboardDevice for Held {
        fn is_down(&self, key_code: i32) -> bool {
            self.0.iter().any(|key| *key as i32 == key_code)
        }
    }

    #[test]
    fn the_yuxing_grid_finds_enter_and_a_letter() {
        let held = Held(vec![Key::Enter, Key::E]);
        let down = keys_down_of(TypingKeyboard::Yuxing, &held);
        // Enter (row 11, column 1) and E (row 4, column 2), as `mapper169.cpp`'s `keyMap`.
        assert_eq!((1 << (11 * 8 + 1)) | (1 << (4 * 8 + 2)), down);
    }

    #[test]
    fn the_pec586_grid_finds_a_letter_and_both_shifts() {
        let held = Held(vec![Key::A, Key::ShiftRight]);
        let down = keys_down_of(TypingKeyboard::Pec586, &held);
        // A (row 2, bit 3) and Shift (row 0, bit 7).
        assert_eq!((1 << (2 * 8 + 3)) | (1 << 7), down);
    }

    #[test]
    fn every_subor_key_has_a_pc_key() {
        for row in zax_nes::input::SUBOR_ROWS {
            for key in row.into_iter().filter(|key| *key != SuborKey::None) {
                let reached = Key::ALL.iter().any(|pc| subor_key(*pc, &Held(Vec::new())) == Some(key));
                assert!(reached, "{key:?}");
            }
        }
    }

    #[test]
    fn every_famicom_key_has_a_pc_key() {
        for key in zax_nes::input::FAMILY_KEYS {
            let reached = Key::ALL.iter().any(|pc| family_key(*pc, &Held(Vec::new())) == Some(key));
            assert!(reached, "{key:?}");
        }
    }
}
