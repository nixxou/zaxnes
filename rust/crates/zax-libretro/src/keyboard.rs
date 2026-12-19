//! LIBRETRO-PORTABLE L5: the frontend's keyboard as the Famicom keyboards (Family BASIC, Subor,
//! Dongda PEC-586, Bit-79, the UM6578's and the Doctor PC Jr.'s PS/2 keyboards, the Yuxing
//! computers'), with the application's tables (`zax_ports::keyboards`), and the computers' mice
//! (Subor's, the BBK's PS/2, the UM6578's) from the frontend's mouse.
//!
//! The frontend reports keys by `RETROK_*`, the key's symbol (`RetroArch`'s keyboard follows
//! the system's layout): a letter key is the letter it prints, as the application has it. In
//! `RetroArch` turn the Game Focus on (Scroll Lock) so that the keys go to the game rather than
//! to the frontend's hotkeys.

use zax_ports::keyboards::{KeyboardDevice, KeyboardDevices};
use zax_ports::keys::Key;

/// The `RETROK_*` of `key`, none for a key the frontend does not report.
#[must_use]
#[allow(clippy::too_many_lines)] // One arm a key.
pub const fn retrok_of(key: Key) -> Option<u32> {
    let code = key as i32;
    // The printing keys share their code with `RETROK_*`, the letters in lower case.
    if code >= 65 && code <= 90 {
        #[allow(clippy::cast_sign_loss)] // 65 to 90.
        return Some(code as u32 + 32);
    }
    Some(match key {
        Key::Space => 32,
        Key::Apostrophe => 39,
        Key::Comma => 44,
        Key::Minus => 45,
        Key::Period => 46,
        Key::Slash => 47,
        Key::Number0 => 48,
        Key::Number1 => 49,
        Key::Number2 => 50,
        Key::Number3 => 51,
        Key::Number4 => 52,
        Key::Number5 => 53,
        Key::Number6 => 54,
        Key::Number7 => 55,
        Key::Number8 => 56,
        Key::Number9 => 57,
        Key::Semicolon => 59,
        Key::Equal => 61,
        Key::LeftBracket => 91,
        Key::BackSlash => 92,
        Key::RightBracket => 93,
        Key::GraveAccent => 96,
        // The ISO key left of Z (`RETROK_OEM_102`).
        Key::World2 => 323,
        Key::Escape => 27,
        Key::Enter => 13,
        Key::Tab => 9,
        Key::Backspace => 8,
        Key::Insert => 277,
        Key::Delete => 127,
        Key::Right => 275,
        Key::Left => 276,
        Key::Down => 274,
        Key::Up => 273,
        Key::PageUp => 280,
        Key::PageDown => 281,
        Key::Home => 278,
        Key::End => 279,
        Key::CapsLock => 301,
        Key::ScrollLock => 302,
        Key::NumLock => 300,
        Key::PrintScreen => 316,
        Key::Pause => 19,
        Key::F1 => 282,
        Key::F2 => 283,
        Key::F3 => 284,
        Key::F4 => 285,
        Key::F5 => 286,
        Key::F6 => 287,
        Key::F7 => 288,
        Key::F8 => 289,
        Key::F9 => 290,
        Key::F10 => 291,
        Key::F11 => 292,
        Key::F12 => 293,
        Key::F13 => 294,
        Key::F14 => 295,
        Key::F15 => 296,
        Key::Keypad0 => 256,
        Key::Keypad1 => 257,
        Key::Keypad2 => 258,
        Key::Keypad3 => 259,
        Key::Keypad4 => 260,
        Key::Keypad5 => 261,
        Key::Keypad6 => 262,
        Key::Keypad7 => 263,
        Key::Keypad8 => 264,
        Key::Keypad9 => 265,
        Key::KeypadDecimal => 266,
        Key::KeypadDivide => 267,
        Key::KeypadMultiply => 268,
        Key::KeypadSubtract => 269,
        Key::KeypadAdd => 270,
        Key::KeypadEnter => 271,
        Key::KeypadEqual => 272,
        Key::ShiftLeft => 304,
        Key::ControlLeft => 306,
        Key::AltLeft => 308,
        Key::SuperLeft => 311,
        Key::ShiftRight => 303,
        Key::ControlRight => 305,
        Key::AltRight => 307,
        Key::SuperRight => 312,
        Key::Menu => 319,
        _ => return None,
    })
}

/// The frontend's keyboard: `held(retrok)` says whether a `RETROK_*` key is down.
pub struct Frontend<F: Fn(u32) -> bool>(pub F);

impl<F: Fn(u32) -> bool> KeyboardDevice for Frontend<F> {
    fn is_down(&self, key_code: i32) -> bool {
        Key::from_code(key_code)
            .and_then(retrok_of)
            .is_some_and(|retrok| (self.0)(retrok))
    }
}

/// Whether the game has a keyboard, a tape player or a computer's mouse to plug.
#[must_use]
pub const fn any(devices: &KeyboardDevices) -> bool {
    devices.kind.is_some()
        || devices.recorder.is_some()
        || devices.subor_mouse.is_some()
        || devices.ps2.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zax_ports::keyboards::{keys_down_of, TypingKeyboard};

    #[test]
    fn every_key_the_keyboards_read_has_a_retrok() {
        // Every key reaches the frontend but GLFW's World 1 and F16 and over, which `libretro.h`
        // has not (the Famicom keyboards read none of them).
        for key in Key::ALL {
            let beyond = key.code() > Key::F15.code() && key.code() < Key::Keypad0.code();
            if *key != Key::World1 && !beyond {
                assert!(retrok_of(*key).is_some(), "{key:?}");
            }
        }
        assert_eq!(Some(97), retrok_of(Key::A));
        assert_eq!(Some(304), retrok_of(Key::ShiftLeft));
    }

    #[test]
    fn the_frontends_keys_type_on_the_family_basic_keyboard() {
        // RETROK_a and RETROK_RETURN held.
        let keyboard = Frontend(|retrok| retrok == 97 || retrok == 13);
        let down = keys_down_of(TypingKeyboard::Family, &keyboard);
        assert_eq!(2, down.count_ones());
        let pec = keys_down_of(TypingKeyboard::Pec586, &Frontend(|retrok| retrok == 97));
        // A, row 2 bit 3 of the PEC-586's grid.
        assert_eq!(1 << (2 * 8 + 3), pec);
    }
}
