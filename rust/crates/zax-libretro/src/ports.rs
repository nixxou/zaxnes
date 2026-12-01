//! Lot CONTROLLER, phase P7: the devices the frontend plugs into the two ports, and its light
//! gun as the Zapper reads it.
//!
//! The frontend owns the mapping of its devices and its hotkeys; the core only says what each
//! port can hold ([`PORT_DEVICES`], `RETRO_ENVIRONMENT_SET_CONTROLLER_INFO`) and follows what
//! the frontend plugs (`retro_set_controller_port_device`). "Auto", the device a frontend
//! plugs before the player chose anything, leaves the port to the game: the VS. System
//! cabinet, the game database, the 3dSen profile, then two controllers (`zax_ports::resolve`,
//! the order the application follows). Any other device is the player's choice for the port.

use std::ffi::CStr;

use zax_ports::PortDevice;

/// `RETRO_DEVICE_NONE`.
pub const DEVICE_NONE: u32 = 0;
/// `RETRO_DEVICE_JOYPAD`.
pub const DEVICE_JOYPAD: u32 = 1;
/// `RETRO_DEVICE_LIGHTGUN`.
pub const DEVICE_LIGHTGUN: u32 = 4;
/// `RETRO_DEVICE_MASK`: the device class of a device type, its subclass left out.
const DEVICE_MASK: u32 = 0xFF;

/// `RETRO_DEVICE_SUBCLASS(base, id)`.
#[must_use]
pub const fn subclass(base: u32, id: u32) -> u32 {
    ((id + 1) << 8) | base
}

/// "Auto": the plain `RetroPad`, which is what a frontend plugs into a port nobody chose a
/// device for. The game decides what the port holds.
pub const DEVICE_AUTO: u32 = DEVICE_JOYPAD;
/// A NES pad, whatever the game.
pub const DEVICE_NES_PAD: u32 = subclass(DEVICE_JOYPAD, 0);
/// The Zapper, read from the frontend's light gun.
pub const DEVICE_ZAPPER: u32 = subclass(DEVICE_LIGHTGUN, 0);

/// The devices each of the two ports offers, in the order the frontend lists them.
pub const PORT_DEVICES: [(&CStr, u32); 4] = [
    (c"Auto", DEVICE_AUTO),
    (c"NES pad", DEVICE_NES_PAD),
    (c"Zapper", DEVICE_ZAPPER),
    (c"Nothing", DEVICE_NONE),
];

/// What the frontend's `device` chooses for a port: `None` for "Auto" (and for a device the
/// core never declared), which leaves the port to the game. A plain light gun is the Zapper
/// too (what the core declared before this phase, and what a frontend's saved setting may
/// still hold).
#[must_use]
pub const fn choice_of(device: u32) -> Option<PortDevice> {
    if device == DEVICE_AUTO {
        return None;
    }
    if device == DEVICE_NONE {
        return Some(PortDevice::Nothing);
    }
    match device & DEVICE_MASK {
        DEVICE_JOYPAD => Some(PortDevice::Controller),
        DEVICE_LIGHTGUN => Some(PortDevice::Zapper),
        _ => None,
    }
}

/// What the frontend's light gun reports for one frame (`RETRO_DEVICE_ID_LIGHTGUN_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gun {
    /// `SCREEN_X`: -0x7fff (left) to 0x7fff (right) of the game's viewport, which is the
    /// picture the core shows.
    pub x: i16,
    /// `SCREEN_Y`: -0x7fff (top) to 0x7fff (bottom) of the viewport.
    pub y: i16,
    /// `IS_OFFSCREEN`: the gun points away from the viewport.
    pub offscreen: bool,
    /// `TRIGGER`.
    pub trigger: bool,
    /// `RELOAD`: a shot off the screen, as the second button of an arcade gun.
    pub reload: bool,
}

impl Gun {
    /// Where the gun points on the picture shown, 0 to 1 across and down; `None` away from it
    /// (off the screen, or the shot off the screen held).
    #[must_use]
    pub fn point(self) -> Option<(f32, f32)> {
        if self.reload || self.offscreen {
            return None;
        }
        let along = |value: i16| ((f32::from(value) + 32767.0) / 65534.0).clamp(0.0, 1.0);
        Some((along(self.x), along(self.y)))
    }

    /// Whether the Zapper's trigger is pulled: the trigger, or the shot off the screen.
    #[must_use]
    pub const fn pulls(self) -> bool {
        self.trigger || self.reload
    }
}
