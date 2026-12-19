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
/// `RETRO_DEVICE_MOUSE`.
pub const DEVICE_MOUSE: u32 = 2;
/// `RETRO_DEVICE_LIGHTGUN`.
pub const DEVICE_LIGHTGUN: u32 = 4;
/// `RETRO_DEVICE_ANALOG`.
pub const DEVICE_ANALOG: u32 = 5;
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
/// Release audit (2026-12-19): the Arkanoid paddle (NES or Famicom, as the game database names
/// it), its knob turned by the frontend's mouse, the pad's left stick or its L2 and R2.
pub const DEVICE_PADDLE: u32 = subclass(DEVICE_MOUSE, 0);
/// The Super NES mouse, read from the frontend's mouse.
pub const DEVICE_SNES_MOUSE: u32 = subclass(DEVICE_MOUSE, 1);
/// A mat: the Power Pad (NES) or the Family Trainer (Famicom), its twelve buttons on the
/// `RetroPad`'s ([`MAT_BUTTONS`]).
pub const DEVICE_MAT: u32 = subclass(DEVICE_JOYPAD, 1);

/// The devices each of the two ports offers, in the order the frontend lists them. An
/// accessory is played on port 2 only, as on the console.
pub const PORT_DEVICES: [(&CStr, u32); 7] = [
    (c"Auto", DEVICE_AUTO),
    (c"NES pad", DEVICE_NES_PAD),
    (c"Zapper", DEVICE_ZAPPER),
    (c"Arkanoid paddle", DEVICE_PADDLE),
    (c"SNES mouse", DEVICE_SNES_MOUSE),
    (c"Power Pad / Family Trainer", DEVICE_MAT),
    (c"Nothing", DEVICE_NONE),
];

/// The devices of ports 3 and 4: the pads of players three and four, read while the game has
/// its adapter (the Four Score, the Famicom's), as the option "Four players" chooses.
pub const EXTRA_PORT_DEVICES: [(&CStr, u32); 1] = [(c"NES pad", DEVICE_JOYPAD)];

/// What the frontend's `device` chooses for a port: `None` for "Auto" (and for a device the
/// core never declared), which leaves the port to the game. A plain light gun is the Zapper
/// too (what the core declared before this phase, and what a frontend's saved setting may
/// still hold), a plain mouse the Super NES mouse.
#[must_use]
pub const fn choice_of(device: u32) -> Option<PortDevice> {
    match device {
        DEVICE_AUTO => return None,
        DEVICE_NONE => return Some(PortDevice::Nothing),
        DEVICE_MAT => return Some(PortDevice::Mat),
        DEVICE_PADDLE => return Some(PortDevice::Paddle),
        _ => {}
    }
    match device & DEVICE_MASK {
        DEVICE_JOYPAD => Some(PortDevice::Controller),
        DEVICE_LIGHTGUN => Some(PortDevice::Zapper),
        DEVICE_MOUSE => Some(PortDevice::Mouse),
        _ => None,
    }
}

/// The `RetroPad` buttons of the mat's buttons 1 to 12 (`RETRO_DEVICE_ID_JOYPAD_*`): B, A, Y,
/// X, L, R, Left, Right, Up, Down, Select, Start. Button 1 is the top left one of the side
/// with numbers (side B of the Power Pad), row after row.
pub const MAT_BUTTONS: [u32; 12] = [0, 8, 1, 9, 10, 11, 6, 7, 4, 5, 2, 3];

/// The mat's buttons held, button 1 in bit 0, from `held` (whether a `RetroPad` button is down).
#[must_use]
pub fn mat_word(held: impl Fn(u32) -> bool) -> u16 {
    MAT_BUTTONS
        .iter()
        .enumerate()
        .filter(|(_, id)| held(**id))
        .fold(0, |word, (bit, _)| word | (1 << bit))
}

/// What the frontend reports for the paddle in one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PaddleInput {
    /// The mouse's motion to the right since the last frame, in its counts.
    pub mouse_dx: i16,
    /// The pad's left stick, -0x7fff (left) to 0x7fff (right).
    pub stick_x: i16,
    /// L2 held: the knob turned left; R2 held: right.
    pub left: bool,
    pub right: bool,
    /// The paddle's button: the mouse's left button, or the pad's A or B.
    pub button: bool,
}

/// The mouse counts of the knob's whole travel.
const MOUSE_TRAVEL: f32 = 320.0;
/// The share of the travel the stick held all the way, or L2 or R2, turns the knob a frame.
const PAD_SPEED: f32 = 0.025;
/// The stick's dead zone, out of 0x7fff.
const STICK_DEAD_ZONE: i16 = 0x1800;

/// Where the paddle's knob is after `input`, from `knob` (0 at one end of its travel, 1 at
/// the other).
#[must_use]
pub fn turn_knob(knob: f32, input: PaddleInput) -> f32 {
    let mut knob = knob + f32::from(input.mouse_dx) / MOUSE_TRAVEL;
    if input.stick_x.unsigned_abs() > STICK_DEAD_ZONE.unsigned_abs() {
        knob += f32::from(input.stick_x) / 32767.0 * PAD_SPEED;
    }
    if input.left {
        knob -= PAD_SPEED;
    }
    if input.right {
        knob += PAD_SPEED;
    }
    knob.clamp(0.0, 1.0)
}

/// LIBRETRO-PORTABLE L1: what aims a port's Zapper, as the application's aim modes: the
/// frontend's light gun (its mouse, a gun, a touch screen), or the left stick of pad 1 or pad 2,
/// absolute or relative (`zax_ports::aim`). With a stick, R2 is the trigger and L2 the shot off
/// the screen, the application's defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZapperAim {
    #[default]
    LightGun,
    Stick {
        /// The frontend's port whose pad aims: 0 for pad 1, 1 for pad 2.
        pad: u8,
        aim: zax_ports::aim::StickAim,
    },
}

impl ZapperAim {
    /// The choices, as the option lists them.
    pub const ALL: [(&'static str, Self); 5] = [
        ("Light gun", Self::LightGun),
        (
            "Pad 1 stick, absolute",
            Self::Stick {
                pad: 0,
                aim: zax_ports::aim::StickAim::Absolute,
            },
        ),
        (
            "Pad 1 stick, relative",
            Self::Stick {
                pad: 0,
                aim: zax_ports::aim::StickAim::Relative,
            },
        ),
        (
            "Pad 2 stick, absolute",
            Self::Stick {
                pad: 1,
                aim: zax_ports::aim::StickAim::Absolute,
            },
        ),
        (
            "Pad 2 stick, relative",
            Self::Stick {
                pad: 1,
                aim: zax_ports::aim::StickAim::Relative,
            },
        ),
    ];

    /// The choice named `text`, none for a name not of the list.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(name, _)| *name == text)
            .map(|(_, aim)| *aim)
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
