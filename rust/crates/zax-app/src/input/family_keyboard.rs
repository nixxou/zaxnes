//! Lot KEYBOARDS (owner request, 2026-12-10): the PC keyboard as the Family BASIC keyboard.
//!
//! A letter is the letter the PC key prints (an AZERTY keyboard's A types A); the other keys
//! go by their place, the Famicom's JIS layout laid on a US one: `@` and `[` right of P, `:`
//! and `]` right of `;`, `^` and `Yen` right of `-`, `_` left of the right Shift (the ISO key
//! left of Z, or End). GRPH is the left Alt, KANA the right Alt, STOP Pause or End, CLR HOME
//! Home, DEL Backspace or Delete, INS Insert.

use zax_nes::input::FamilyKey;
use zax_platform::input::{Key, KeyboardDevice};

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
pub fn family_key(key: Key) -> Option<FamilyKey> {
    if let Some(letter) = key.printed_letter() {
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
        .filter(|key| keyboard.is_down(**key as i32))
        .filter_map(|key| family_key(*key))
        .fold(0, |down, key| down | (1_u128 << key.number()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_famicom_key_has_a_pc_key() {
        for key in zax_nes::input::FAMILY_KEYS {
            let reached = Key::ALL.iter().any(|pc| family_key(*pc) == Some(key));
            assert!(reached, "{key:?}");
        }
    }
}
