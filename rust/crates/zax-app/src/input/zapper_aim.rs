//! Lot LIGHTGUN (owner request, 2026-11-29): what aims the Zapper, besides the system pointer.
//!
//! Each displayed frame, the aim is a point of the render target (pixels, origin top left), the
//! trigger and the shot off the screen, read from the source the settings choose:
//!
//! - **System pointer**: nothing here, the host keeps the mouse (or the finger) as before;
//! - **RawInput device**: one mouse or gun of the system on its own ([`RawMice`]). A gun in
//!   absolute mode gives a point of the screen, turned into a point of the window; a device that
//!   moves by steps moves a sight. Its left button is the trigger, its right button the shot off
//!   the screen (the reload of most guns);
//! - **Stick (absolute)**: the stick's position *is* the aim, the centre of the window at rest
//!   and its edge with the stick held all the way;
//! - **Stick (relative)**: the stick moves a sight, which stays where it is when the stick comes
//!   back to rest.
//!
//! In the stick modes the trigger and the shot off the screen are pad buttons of their own.
//! What this gives goes through the same aiming as the pointer (the ray through the camera onto
//! the picture, curvature included): only the point changes.

// RawInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use zax_platform::input::raw_mouse::{RawMice, BUTTON_LEFT, BUTTON_RIGHT};
use zax_platform::input::{standard_gamepad as pad, GamepadDevice, GamepadHub, PhysicalControl};
use zax_settings::catalogue::SettingId;
use zax_settings::model::SettingsModel;

/// What aims the Zapper (`input.zapper_aim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AimMode {
    /// The system pointer, as before.
    #[default]
    System,
    /// One RawInput device.
    Raw,
    /// A stick whose position is the aim.
    StickAbsolute,
    /// A stick that moves a sight.
    StickRelative,
}

impl AimMode {
    /// The mode of the setting's value.
    #[must_use]
    pub const fn from_value(value: i32) -> Self {
        match value {
            1 => Self::Raw,
            2 => Self::StickAbsolute,
            3 => Self::StickRelative,
            _ => Self::System,
        }
    }
}

/// The settings of the aim, read from the model once a frame.
#[derive(Debug, Clone, PartialEq)]
pub struct AimSettings {
    pub mode: AimMode,
    /// The RawInput device path; empty: every mouse and gun together.
    pub device: String,
    /// The pad identity; empty: player 1's pad.
    pub pad: String,
    /// The stick axes (0 left X, 1 left Y, 2 right X, 3 right Y) and their inversion.
    pub axes: [i32; 2],
    pub invert: [bool; 2],
    pub deadzone: f32,
    /// Screen heights a second the sight crosses with the stick held all the way.
    pub speed: f32,
    /// The pad buttons of the trigger and of the shot off the screen (`ZAPPER_BUTTONS` of the
    /// settings table; -1 none).
    pub trigger: i32,
    pub offscreen: i32,
}

impl AimSettings {
    /// The aim's settings of `model`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // small settings
    pub fn of(model: &SettingsModel) -> Self {
        let int = |id| model.get(id).as_int();
        let float = |id| model.get(id).as_float();
        let text = |id| model.get(id).as_text().to_owned();
        Self {
            mode: AimMode::from_value(int(SettingId::InputZapperAim)),
            device: text(SettingId::InputZapperDevice),
            pad: text(SettingId::InputZapperPad),
            axes: [int(SettingId::InputZapperAxisX), int(SettingId::InputZapperAxisY)],
            invert: [
                model.get(SettingId::InputZapperInvertX).as_bool(),
                model.get(SettingId::InputZapperInvertY).as_bool(),
            ],
            deadzone: float(SettingId::InputZapperDeadzone),
            speed: float(SettingId::InputZapperSpeed),
            trigger: int(SettingId::InputZapperTrigger),
            offscreen: int(SettingId::InputZapperOffscreen),
        }
    }
}

/// The aim of one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZapperAim {
    /// The point aimed at, in render-target pixels (origin top left).
    pub pointer: [f32; 2],
    /// Whether the trigger is held.
    pub trigger: bool,
    /// Whether the gun is fired off the screen (the reload of the shooting games).
    pub offscreen: bool,
}

/// Where the window's client area is on the screen, in screen pixels: left, top, width,
/// height. A gun in absolute mode reports a point of the screen.
pub type WindowRect = [f32; 4];

/// The aim's state from frame to frame: the RawInput reader, started the first time it is
/// wanted, and the sight of the relative modes.
#[derive(Debug, Default)]
pub struct ZapperAimer {
    raw: Option<RawMice>,
    /// The sight, as a share of the render target (0 to 1 each way); none until first placed.
    sight: Option<[f32; 2]>,
}

impl ZapperAimer {
    /// The RawInput reader, started now if it was not.
    pub fn raw_mice(&mut self) -> &RawMice {
        self.raw.get_or_insert_with(RawMice::start)
    }

    /// The aim of this frame, `None` in the system pointer's mode. `size` is the render
    /// target's, `window` where its client area is on the screen, `hub` the pads, `player_pad`
    /// the identity of player 1's pad and `seconds` the time since the last frame.
    pub fn sample(
        &mut self,
        settings: &AimSettings,
        size: [f32; 2],
        window: Option<WindowRect>,
        (hub, player_pad): (&dyn GamepadHub, Option<&str>),
        seconds: f32,
    ) -> Option<ZapperAim> {
        match settings.mode {
            AimMode::System => {
                self.sight = None;
                None
            }
            AimMode::Raw => Some(self.sample_raw(settings, size, window)),
            AimMode::StickAbsolute | AimMode::StickRelative => {
                let identity = if settings.pad.is_empty() {
                    player_pad
                } else {
                    Some(settings.pad.as_str())
                };
                let device = identity.and_then(|identity| {
                    hub.devices()
                        .iter()
                        .find(|device| device.identity().eq_ignore_ascii_case(identity))
                        .map(AsRef::as_ref)
                });
                Some(self.sample_stick(settings, size, device, seconds))
            }
        }
    }

    fn sample_raw(
        &mut self,
        settings: &AimSettings,
        size: [f32; 2],
        window: Option<WindowRect>,
    ) -> ZapperAim {
        let state = self.raw_mice().take(&settings.device).unwrap_or_default();
        let sight = self.sight.get_or_insert([0.5, 0.5]);
        if let (Some([x, y]), Some([left, top, width, height])) = (state.absolute, window) {
            if width > 0.0 && height > 0.0 {
                *sight = [(x - left) / width, (y - top) / height];
            }
        } else {
            // Steps: one count a pixel of the window, as the system pointer moves.
            let width = window.map_or(size[0], |rect| rect[2]).max(1.0);
            let height = window.map_or(size[1], |rect| rect[3]).max(1.0);
            sight[0] = (sight[0] + state.moved[0] / width).clamp(0.0, 1.0);
            sight[1] = (sight[1] + state.moved[1] / height).clamp(0.0, 1.0);
        }
        let sight = *sight;
        ZapperAim {
            pointer: [sight[0] * size[0], sight[1] * size[1]],
            trigger: state.buttons & BUTTON_LEFT != 0,
            offscreen: state.buttons & BUTTON_RIGHT != 0,
        }
    }

    fn sample_stick(
        &mut self,
        settings: &AimSettings,
        size: [f32; 2],
        device: Option<&dyn GamepadDevice>,
        seconds: f32,
    ) -> ZapperAim {
        let axis = |which: usize| -> f32 {
            let Some(device) = device else {
                return 0.0;
            };
            let index = settings.axes[which].clamp(0, pad::AXIS_COUNT - 1);
            let value = device.value(PhysicalControl::axis(index, 1))
                - device.value(PhysicalControl::axis(index, -1));
            // The pads count up upwards, the screen downwards.
            let value = if index % 2 == 1 { -value } else { value };
            if settings.invert[which] {
                -value
            } else {
                value
            }
        };
        let stick = dead_zone([axis(0), axis(1)], settings.deadzone);
        let sight = if settings.mode == AimMode::StickRelative {
            let sight = self.sight.get_or_insert([0.5, 0.5]);
            // `speed` screen heights a second, the same distance both ways on screen.
            let step = settings.speed * seconds.clamp(0.0, 0.1);
            let aspect = (size[1] / size[0].max(1.0)).max(0.01);
            sight[0] = (sight[0] + stick[0] * step * aspect).clamp(0.0, 1.0);
            sight[1] = (sight[1] + stick[1] * step).clamp(0.0, 1.0);
            *sight
        } else {
            self.sight = None;
            [0.5 + stick[0] * 0.5, 0.5 + stick[1] * 0.5]
        };
        let held = |button: i32| device.is_some_and(|device| button_held(device, button));
        ZapperAim {
            pointer: [sight[0] * size[0], sight[1] * size[1]],
            trigger: held(settings.trigger),
            offscreen: held(settings.offscreen),
        }
    }
}

/// The stick with its dead zone taken out: nothing inside it, then the rest stretched back to
/// the full range, the direction kept.
#[must_use]
pub fn dead_zone(stick: [f32; 2], zone: f32) -> [f32; 2] {
    let length = stick[0].hypot(stick[1]);
    let zone = zone.clamp(0.0, 0.95);
    if length <= zone || length <= f32::EPSILON {
        return [0.0, 0.0];
    }
    let scaled = ((length - zone) / (1.0 - zone)).min(1.0);
    [stick[0] / length * scaled, stick[1] / length * scaled]
}

/// Whether the pad button of the settings' list (`ZAPPER_BUTTONS`: A, B, X, Y, L1, R1, L2, R2)
/// is held on `device`.
fn button_held(device: &dyn GamepadDevice, button: i32) -> bool {
    let control = match button {
        0 => PhysicalControl::button(pad::SOUTH),
        1 => PhysicalControl::button(pad::EAST),
        2 => PhysicalControl::button(pad::WEST),
        3 => PhysicalControl::button(pad::NORTH),
        4 => PhysicalControl::button(pad::LEFT_BUMPER),
        5 => PhysicalControl::button(pad::RIGHT_BUMPER),
        6 => PhysicalControl::trigger(pad::LEFT_TRIGGER),
        7 => PhysicalControl::trigger(pad::RIGHT_TRIGGER),
        _ => return false,
    };
    device.value(control) > 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dead_zone_cuts_the_centre_and_keeps_the_edge() {
        assert_eq!([0.0, 0.0], dead_zone([0.1, 0.05], 0.15));
        let [x, y] = dead_zone([1.0, 0.0], 0.15);
        assert!((x - 1.0).abs() < 1e-6 && y.abs() < 1e-6);
        let [x, _] = dead_zone([0.575, 0.0], 0.15);
        assert!((x - 0.5).abs() < 1e-3, "{x}");
    }

    #[test]
    fn the_system_mode_leaves_the_pointer_alone() {
        struct NoPads;
        impl GamepadHub for NoPads {
            fn devices(&self) -> &[Box<dyn GamepadDevice>] {
                &[]
            }
            fn poll(&mut self) {}
        }
        let mut aimer = ZapperAimer::default();
        let settings = AimSettings {
            mode: AimMode::System,
            device: String::new(),
            pad: String::new(),
            axes: [0, 1],
            invert: [false, false],
            deadzone: 0.15,
            speed: 1.0,
            trigger: 7,
            offscreen: 6,
        };
        assert_eq!(
            None,
            aimer.sample(&settings, [640.0, 480.0], None, (&NoPads, None), 0.016)
        );
        // A stick mode with no pad aims at the centre, nothing held.
        let stick = AimSettings {
            mode: AimMode::StickAbsolute,
            ..settings
        };
        assert_eq!(
            Some(ZapperAim {
                pointer: [320.0, 240.0],
                trigger: false,
                offscreen: false
            }),
            aimer.sample(&stick, [640.0, 480.0], None, (&NoPads, None), 0.016)
        );
    }
}
