//! Lot KEYBOARDS: the PC keyboard as the Famicom keyboards. The tables and the rules live in
//! `zax_ports::keyboards` (shared with the libretro core, lot LIBRETRO-PORTABLE L5); this is
//! the platform's keyboard read through them, its letters as the system's layout prints them.

use crate::emulation::host::TypingKeyboard;

/// The platform's keyboard, as `zax_ports::keyboards` reads one.
struct Platform<'a>(&'a dyn zax_platform::input::KeyboardDevice);

impl zax_ports::keyboards::KeyboardDevice for Platform<'_> {
    fn is_down(&self, key_code: i32) -> bool {
        self.0.is_down(key_code)
    }

    fn printed_letter(&self, key: zax_ports::keys::Key) -> Option<char> {
        zax_platform::input::Key::from_code(key.code())
            .and_then(zax_platform::input::Key::printed_letter)
    }
}

/// The keys of the keyboard `kind` the PC keys held make, in that keyboard's numbering.
#[must_use]
pub fn keys_down_of(
    kind: TypingKeyboard,
    keyboard: &dyn zax_platform::input::KeyboardDevice,
) -> u128 {
    zax_ports::keyboards::keys_down_of(kind, &Platform(keyboard))
}
