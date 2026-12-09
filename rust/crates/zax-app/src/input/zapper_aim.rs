//! What a Zapper aims at each displayed frame (lot LIGHTGUN, then lot CONTROLLER P2), read from
//! what its [`ZapperConfig`] says:
//!
//! - **System pointer**: the mouse (or the finger), a point of the window;
//! - **RawInput device**: one mouse or gun of the system on its own ([`RawMice`]). A gun that
//!   reports a point of the screen aims at that point, through its calibration, turned into a
//!   point of the window; a device that moves by steps moves a sight;
//! - **Stick (absolute)**: the stick's position *is* the aim, the centre of the zone at rest
//!   and its edge with the stick held all the way;
//! - **Stick (relative)**: the stick moves a sight, which stays where it is when the stick comes
//!   back to rest.
//!
//! A sight (a stick, a mouse that moves by steps) travels in the **zone** of the Zapper: the
//! game picture, its visible part or the whole of it, in which case the aim is an NES pixel
//! straight away, whatever the camera shows; or the window, in which case it is a point of the
//! window, aimed through the camera as the pointer is. The pointer and a gun that reports a
//! point of the screen always aim through the window.
//!
//! The trigger and the shot off the screen are read from the triggers of the Zapper, each a
//! control of a device of its own.
//!
//! Lot CONTROLLER P3: a Zapper whose aiming device is **not there** (the pad unplugged, the
//! gun absent) is aimed with the system pointer until it comes back ([`AimDevice`]), which is
//! what the notice of the game's devices says.

// RawInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use zax_nes::ZapperPosition;
use zax_platform::input::raw_mouse::{RawMice, RawMouseInfo, RawMouseState};
use zax_platform::input::wiimote::aim::{self as ir_aim, AimFilter, Tracker};
use zax_platform::input::{GamepadDevice, GamepadHub, KeyboardDevice};

use super::input_action::InputAction;
use super::zapper_config::{
    axis_value, AimMode, AimZone, GunButton, GunCalibration, PadRef, TriggerBinding,
    TriggerControl, TriggerDevice, ZapperAction, ZapperConfig,
};

/// The NES picture, in pixels.
const PICTURE: [f32; 2] = [256.0, 240.0];

/// What a Zapper aims at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AimTarget {
    /// A point of the render target, in pixels (origin top left), aimed through the camera.
    Pointer([f32; 2]),
    /// An NES pixel, straight away.
    Pixel(ZapperPosition),
}

/// The aim of one Zapper for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZapperAim {
    /// What it aims at.
    pub target: AimTarget,
    /// Whether the trigger is held.
    pub trigger: bool,
    /// Whether the gun is fired off the screen (the reload of the shooting games).
    pub offscreen: bool,
    /// Whether a sight is drawn where it aims.
    pub sight: bool,
}

/// Where the window's client area is on the screen, in screen pixels: left, top, width,
/// height. A gun in absolute mode reports a point of the screen.
pub type WindowRect = [f32; 4];

/// What the aim reads of a frame, besides the RawInput devices.
#[derive(Clone, Copy)]
pub struct AimFrame<'a> {
    /// The size of the render target, in pixels.
    pub size: [f32; 2],
    /// Where the window is on the screen, when known.
    pub window: Option<WindowRect>,
    /// The pads.
    pub hub: &'a dyn GamepadHub,
    /// The identity of the pad playing each player.
    pub player_pads: [Option<&'a str>; 2],
    /// The keyboard, if there is one.
    pub keyboard: Option<&'a dyn KeyboardDevice>,
    /// The system pointer, in render-target pixels.
    pub pointer: [f32; 2],
    /// The buttons of the system mouse held, a bit each (`1 << MOUSE_LEFT` and so on).
    pub mouse_buttons: u8,
    /// The sides of the game picture the overscan cuts, in NES pixels: left, top, right,
    /// bottom.
    pub cut: [i32; 4],
    /// The time since the last frame.
    pub seconds: f32,
    /// The Hotkey button of the pads (P4), none for no button: while it is held on a pad, the
    /// controls of that pad pull no trigger (they are the Hotkey combinations').
    pub hotkey: Option<zax_platform::input::PhysicalControl>,
    /// Whether the Hotkey is held from elsewhere than a pad's own button (the console
    /// interface's menu button).
    pub hotkey_held: bool,
}

/// The device that aims a Zapper, as it is found now (lot CONTROLLER P3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AimDevice {
    /// The system pointer: the mouse, or the finger.
    Pointer,
    /// A `RawInput` gun or mouse, by its name; none for every mouse and gun together.
    Raw(Option<String>),
    /// The stick of a pad, by its name.
    Stick(String),
    /// A Wii Remote's camera, by the remote's name (lot WIIMOTE).
    Remote(String),
    /// The device the Zapper is set to is not there: the system pointer aims meanwhile.
    Missing,
}

impl AimDevice {
    /// Whether the system pointer aims: the Zapper is set to it, or its device is not there.
    #[must_use]
    pub const fn is_the_pointer(&self) -> bool {
        matches!(self, Self::Pointer | Self::Missing)
    }
}

/// What is known of the system's `RawInput` devices: whether they are read at all, and the
/// ones connected (an empty list while the reading has not listed them yet).
#[derive(Debug, Clone, Copy, Default)]
pub struct RawPresence<'a> {
    /// Whether the devices are being read.
    pub running: bool,
    /// The devices connected.
    pub devices: &'a [RawMouseInfo],
}

/// The device that aims the Zapper `config`, among the pads of `hub` (the pad of each player
/// in `player_pads`) and the `RawInput` devices `raw`.
#[must_use]
pub fn aim_device(
    config: &ZapperConfig,
    hub: &dyn GamepadHub,
    player_pads: [Option<&str>; 2],
    raw: RawPresence<'_>,
) -> AimDevice {
    match config.mode {
        AimMode::System => AimDevice::Pointer,
        AimMode::Raw if !raw.running => AimDevice::Missing,
        AimMode::Raw if config.raw_device.is_empty() => AimDevice::Raw(None),
        AimMode::Raw => match raw
            .devices
            .iter()
            .find(|device| device.id == config.raw_device)
        {
            Some(device) => AimDevice::Raw(Some(super::raw_names::of(&device.id, raw.devices))),
            // The list is not known yet: the device is taken to be there.
            None if raw.devices.is_empty() => AimDevice::Raw(Some(String::new())),
            None => AimDevice::Missing,
        },
        AimMode::StickAbsolute | AimMode::StickRelative | AimMode::WiiRemote => {
            let identity = match &config.pad {
                PadRef::Player(player) => player_pads.get(*player).copied().flatten(),
                PadRef::Pad(identity) => Some(identity.as_str()),
            };
            let pad = identity.and_then(|identity| find_pad(hub, identity));
            match pad {
                Some(pad) if config.mode != AimMode::WiiRemote => {
                    AimDevice::Stick(pad.display_name().to_owned())
                }
                Some(pad) if pad.wii_remote().is_some() => {
                    AimDevice::Remote(pad.display_name().to_owned())
                }
                _ => AimDevice::Missing,
            }
        }
    }
}

/// What a Wii Remote's camera sees, in camera coordinates (1024 across, 768 down, rows from the
/// top): its spots, and where the calibration's tracker puts the four emitters, those out of
/// the camera's sight too.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RemoteView {
    pub spots: [Option<[f32; 2]>; 4],
    pub emitters: Option<[[f32; 2]; 4]>,
}

/// How far the Wii Remote's aim, in its emitter frame, is spread for the gun calibration, which
/// works on points of a screen: 0 to 1 becomes 0 to this.
pub const REMOTE_POINT_SCALE: f32 = 1000.0;

/// The RawInput devices as the aim reads them: the state of one device since the last frame
/// (its steps, its point of the screen, its buttons), every device together for an empty id.
pub trait RawDevices {
    fn state(&mut self, id: &str) -> RawMouseState;
}

/// No RawInput device at all.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoRawDevices;

impl RawDevices for NoRawDevices {
    fn state(&mut self, _id: &str) -> RawMouseState {
        RawMouseState::default()
    }
}

/// The system's devices, each read once a frame however many Zappers and triggers ask.
struct LiveRawDevices<'a> {
    mice: &'a RawMice,
    frame: &'a mut Vec<(String, RawMouseState)>,
}

impl RawDevices for LiveRawDevices<'_> {
    fn state(&mut self, id: &str) -> RawMouseState {
        if let Some((_, state)) = self.frame.iter().find(|(known, _)| known == id) {
            return *state;
        }
        let state = self.mice.take(id).unwrap_or_default();
        self.frame.push((id.to_owned(), state));
        state
    }
}

/// How a Wii Remote's aim left the emitters' sight (lot WIIMOTE): going out of the screen, the
/// Zapper is away at once (the games' reload gesture); lost on the way, a hand or a reflection
/// in front of the camera, the last aim is held a moment first.
#[derive(Debug, Clone, Copy, Default)]
struct Departure {
    /// The last aim, as a share of the zone, and its speed in zones a second.
    last: Option<([f32; 2], [f32; 2])>,
    /// Seconds since the emitters were lost; none while they are seen.
    lost_for: Option<f32>,
    /// Whether the aim was leaving the screen when they were lost.
    leaving: bool,
}

impl Departure {
    /// How long an aim lost on the way is held, seconds.
    const HOLD: f32 = 0.3;
    /// How far ahead the aim is carried to tell whether it was leaving, seconds.
    const AHEAD: f32 = 0.15;

    /// The emitters are seen: the aim is `share`, `seconds` after the last frame.
    fn seen(&mut self, share: [f32; 2], seconds: f32) {
        let seconds = seconds.clamp(0.001, 0.1);
        let speed = match (self.last, self.lost_for) {
            (Some((before, speed)), None) => [0, 1].map(|axis| {
                // Half of the new speed: one noisy frame does not decide.
                speed[axis] + 0.5 * ((share[axis] - before[axis]) / seconds - speed[axis])
            }),
            _ => [0.0, 0.0],
        };
        self.last = Some((share, speed));
        self.lost_for = None;
        self.leaving = false;
    }

    /// The emitters are not seen this frame, `seconds` after the last one.
    fn lost(&mut self, seconds: f32) {
        let Some(lost_for) = self.lost_for else {
            self.lost_for = Some(0.0);
            self.leaving = self.last.is_none_or(|(share, speed)| {
                (0..2).any(|axis| {
                    let ahead = share[axis] + speed[axis] * Self::AHEAD;
                    !(0.0..=1.0).contains(&ahead)
                })
            });
            return;
        };
        self.lost_for = Some(lost_for + seconds.clamp(0.0, 0.1));
    }

    /// Whether the Zapper is away from the screen.
    fn away(&self) -> bool {
        self.lost_for
            .is_some_and(|lost_for| self.leaving || lost_for >= Self::HOLD)
    }
}

/// The aim's state from frame to frame: the RawInput reader, started the first time it is
/// wanted, and the sight of each port's Zapper.
#[derive(Debug, Default)]
pub struct ZapperAimer {
    raw: Option<RawMice>,
    /// What the devices reported this frame.
    raw_frame: Vec<(String, RawMouseState)>,
    /// The sight of each port, as a share of its zone (0 to 1 each way); none until placed.
    sights: [Option<[f32; 2]>; 2],
    /// The emitters followed by each port's Wii Remote, and by the calibration (the third).
    trackers: [Option<Tracker>; 3],
    /// What steadies each port's Wii Remote aim.
    filters: [AimFilter; 2],
    /// Where the system pointer was at the last frame the mouse accessory followed it, and
    /// what was left of its movement after the whole counts were given.
    mouse_pointer: Option<[f32; 2]>,
    mouse_rest: [f32; 2],
    /// Each port's Wii Remote aim as it left the emitters' sight.
    departures: [Departure; 2],
    /// Where the paddle's knob is, 0 to 1, while the triggers turn it; none before the first
    /// frame (it starts in the middle).
    pub paddle_knob: Option<f32>,
}

impl ZapperAimer {
    /// The RawInput reader, started now if it was not.
    pub fn raw_mice(&mut self) -> &RawMice {
        self.raw.get_or_insert_with(RawMice::start)
    }

    /// Starts a displayed frame: the devices are read anew.
    pub fn begin_frame(&mut self) {
        self.raw_frame.clear();
    }

    /// Forgets the sight of `port`: the next aim starts from the middle.
    pub fn reset_sight(&mut self, port: usize) {
        if let Some(sight) = self.sights.get_mut(port) {
            *sight = None;
        }
    }

    /// The device that aims the Zapper `config` now (lot CONTROLLER P3). The system's RawInput
    /// devices are only looked at (and their reading started) for a Zapper a RawInput device
    /// aims.
    pub fn aim_device(
        &mut self,
        config: &ZapperConfig,
        hub: &dyn GamepadHub,
        player_pads: [Option<&str>; 2],
    ) -> AimDevice {
        if config.mode != AimMode::Raw {
            return aim_device(config, hub, player_pads, RawPresence::default());
        }
        let mice = self.raw_mice();
        let devices = if config.raw_device.is_empty() {
            Vec::new()
        } else {
            mice.devices()
        };
        let presence = RawPresence {
            running: mice.running(),
            devices: &devices,
        };
        aim_device(config, hub, player_pads, presence)
    }

    /// The aim of the Zapper of `port` this frame, set as `config` says. The system's RawInput
    /// devices are only read (and their reading started) for a Zapper that uses one. Lot
    /// CONTROLLER P3: a Zapper whose aiming device is not there is aimed with the system
    /// pointer, with the pointer's triggers.
    pub fn sample(
        &mut self,
        port: usize,
        config: &ZapperConfig,
        calibration: Option<&GunCalibration>,
        frame: &AimFrame<'_>,
    ) -> ZapperAim {
        let on_the_pointer;
        let config = if self.aim_device(config, frame.hub, frame.player_pads) == AimDevice::Missing
        {
            let mut fallback = config.clone();
            fallback.mode = AimMode::System;
            on_the_pointer = fallback;
            &on_the_pointer
        } else {
            config
        };
        if !uses_raw_devices(config) {
            return self.sample_with(port, config, calibration, frame, &mut NoRawDevices);
        }
        let mice = self.raw_mice().clone();
        let mut cache = std::mem::take(&mut self.raw_frame);
        let aim = self.sample_with(
            port,
            config,
            calibration,
            frame,
            &mut LiveRawDevices {
                mice: &mice,
                frame: &mut cache,
            },
        );
        self.raw_frame = cache;
        aim
    }

    /// [`Self::sample`] over the RawInput devices `raw` gives.
    pub fn sample_with(
        &mut self,
        port: usize,
        config: &ZapperConfig,
        calibration: Option<&GunCalibration>,
        frame: &AimFrame<'_>,
        raw: &mut dyn RawDevices,
    ) -> ZapperAim {
        let port = port.min(1);
        let target = match config.mode {
            AimMode::System => {
                self.sights[port] = None;
                AimTarget::Pointer(frame.pointer)
            }
            AimMode::Raw => self.aim_raw(port, config, calibration, frame, raw),
            AimMode::StickAbsolute | AimMode::StickRelative => self.aim_stick(port, config, frame),
            AimMode::WiiRemote => self.aim_remote(port, config, calibration, frame),
        };
        // A remote whose camera lost the emitters aims away from the screen.
        let away = config.mode == AimMode::WiiRemote && self.departures[port].away();
        let actions = config.actions();
        let mut any = |triggers: &[TriggerBinding]| {
            triggers
                .iter()
                .any(|trigger| trigger_held(trigger, config, frame, raw))
        };
        ZapperAim {
            target,
            trigger: any(&actions.trigger),
            offscreen: away || any(&actions.offscreen),
            sight: config.sight && config.mode != AimMode::System,
        }
    }

    /// The buttons of the Bandai Hyper Shot the Zapper `config` is, as the pad buttons the game
    /// reads them as: what its triggers hold this frame. Nothing while its aiming device is not
    /// there (player one's pad still presses them).
    pub fn gun_buttons(&mut self, config: &ZapperConfig, frame: &AimFrame<'_>) -> InputAction {
        if self.aim_device(config, frame.hub, frame.player_pads) == AimDevice::Missing {
            return InputAction::NONE;
        }
        if !uses_raw_devices(config) {
            return gun_buttons_with(config, frame, &mut NoRawDevices);
        }
        let mice = self.raw_mice().clone();
        let mut cache = std::mem::take(&mut self.raw_frame);
        let held = gun_buttons_with(
            config,
            frame,
            &mut LiveRawDevices {
                mice: &mice,
                frame: &mut cache,
            },
        );
        self.raw_frame = cache;
        held
    }

    /// The buttons held on the mat `config` holds the triggers of, button 1 in bit 0.
    pub fn mat_buttons(&mut self, config: &ZapperConfig, frame: &AimFrame<'_>) -> u16 {
        self.with_raw(config, |raw| {
            let actions = config.actions();
            (0..super::zapper_config::MAT_BUTTONS)
                .filter(|button| {
                    actions
                        .of(ZapperAction::Mat(*button))
                        .iter()
                        .any(|trigger| trigger_held(trigger, config, frame, raw))
                })
                .fold(0, |held, button| held | (1 << button))
        })
    }

    /// The Konami Hyper Shot's buttons as the player bound them, by
    /// [`super::zapper_config::RunnerButton`]: `None` for a button bound to nothing, which is
    /// then the player's B or A ([`super::zapper_config::RunnerButton::default_button`]).
    pub fn runner_buttons(&mut self, config: &ZapperConfig, frame: &AimFrame<'_>) -> [Option<bool>; 4] {
        use super::zapper_config::RunnerButton;
        self.with_raw(config, |raw| {
            let actions = config.actions();
            RunnerButton::ALL.map(|button| {
                let triggers = actions.of(ZapperAction::Runner(button));
                (!triggers.is_empty()).then(|| {
                    triggers
                        .iter()
                        .any(|trigger| trigger_held(trigger, config, frame, raw))
                })
            })
        })
    }

    /// The buttons held of the box of buttons `device`, bit `n` its button `n`, as the player
    /// bound them in `config` (the slot of the boxes); a button bound to nothing has its
    /// default ([`super::zapper_config::box_default`]).
    pub fn box_buttons(
        &mut self,
        config: &ZapperConfig,
        device: super::zapper_config::ButtonBox,
        frame: &AimFrame<'_>,
    ) -> u32 {
        use super::zapper_config::{box_default, BUTTON_BOXES};
        let Some(&(_, start)) = BUTTON_BOXES.iter().find(|(entry, _)| *entry == device) else {
            return 0;
        };
        self.with_raw(config, |raw| {
            let actions = config.actions();
            (0..device.buttons())
                .filter(|button| {
                    let place = start + button;
                    let bound = actions.of(ZapperAction::Box(place));
                    let defaults;
                    let triggers = if bound.is_empty() {
                        defaults = box_default(place);
                        &defaults[..]
                    } else {
                        bound
                    };
                    triggers
                        .iter()
                        .any(|trigger| trigger_held(trigger, config, frame, raw))
                })
                .fold(0, |held, button| held | (1 << button))
        })
    }

    /// What the mouse accessory moved since the last frame, in whole counts to the right and
    /// downwards, and its buttons (bit 0 left, bit 1 right): the `RawInput` device of `config`,
    /// or the system pointer. `config.speed` scales the movement.
    #[allow(clippy::cast_possible_truncation)] // a frame's movement, far below 2^31
    pub fn mouse_motion(&mut self, config: &ZapperConfig, frame: &AimFrame<'_>) -> (i32, i32, u8) {
        let (moved, buttons) = if config.mode == AimMode::Raw {
            let state = self.with_raw(config, |raw| raw.state(&config.raw_device));
            self.mouse_pointer = None;
            (state.moved, state.buttons)
        } else {
            let before = self.mouse_pointer.replace(frame.pointer);
            let moved = before.map_or([0.0, 0.0], |before| {
                [frame.pointer[0] - before[0], frame.pointer[1] - before[1]]
            });
            (moved, frame.mouse_buttons)
        };
        let mut counts = [0_i32; 2];
        for axis in 0..2 {
            let wanted = moved[axis] * config.speed + self.mouse_rest[axis];
            let whole = wanted.trunc();
            self.mouse_rest[axis] = wanted - whole;
            counts[axis] = whole.clamp(-1000.0, 1000.0) as i32;
        }
        (counts[0], counts[1], buttons & 0x03)
    }

    /// Forgets where the mouse accessory's pointer was: it is not followed for now.
    pub fn release_mouse(&mut self) {
        self.mouse_pointer = None;
        self.mouse_rest = [0.0, 0.0];
    }

    /// Runs `read` over the system's `RawInput` devices when `config` uses one, over none
    /// otherwise (their reading is not started for nothing).
    fn with_raw<R>(
        &mut self,
        config: &ZapperConfig,
        read: impl FnOnce(&mut dyn RawDevices) -> R,
    ) -> R {
        if !uses_raw_devices(config) {
            return read(&mut NoRawDevices);
        }
        let mice = self.raw_mice().clone();
        let mut cache = std::mem::take(&mut self.raw_frame);
        let result = read(&mut LiveRawDevices {
            mice: &mice,
            frame: &mut cache,
        });
        self.raw_frame = cache;
        result
    }

    fn aim_raw(
        &mut self,
        port: usize,
        config: &ZapperConfig,
        calibration: Option<&GunCalibration>,
        frame: &AimFrame<'_>,
        raw: &mut dyn RawDevices,
    ) -> AimTarget {
        let state = raw.state(&config.raw_device);
        let size = frame.size;
        let point = crate::input::zapper_config::gun_point(&state, config.gun_area);
        if let (Some(point), Some([left, top, width, height])) = (point, frame.window) {
            if width > 0.0 && height > 0.0 {
                // A gun that reports a point of the screen: the screen is its zone.
                let [x, y] = calibration.map_or(point, |calibration| calibration.apply(point));
                let share = [(x - left) / width, (y - top) / height];
                self.sights[port] = Some(share);
                return AimTarget::Pointer([share[0] * size[0], share[1] * size[1]]);
            }
        }
        // Steps: a count is a pixel of the window, as the system pointer moves; in a zone of
        // the game picture, that picture is taken as tall as the window.
        let width = frame.window.map_or(size[0], |rect| rect[2]).max(1.0);
        let height = frame.window.map_or(size[1], |rect| rect[3]).max(1.0);
        let across = match zone_rect(config.zone, frame.cut) {
            Some([_, _, zone_width, zone_height]) => height * zone_width / zone_height,
            None => width,
        };
        let sight = self.sights[port].get_or_insert([0.5, 0.5]);
        sight[0] = (sight[0] + state.moved[0] / across).clamp(0.0, 1.0);
        sight[1] = (sight[1] + state.moved[1] / height).clamp(0.0, 1.0);
        target_of(*sight, config.zone, frame)
    }

    /// Where the Wii Remote of the Zapper `config` points now, as a point for the gun
    /// calibration ([`REMOTE_POINT_SCALE`]), with whether its trigger is pulled; none when its
    /// camera does not see enough emitters. For the calibration screen.
    pub fn remote_point(
        &mut self,
        config: &ZapperConfig,
        hub: &dyn GamepadHub,
        player_pads: [Option<&str>; 2],
    ) -> (Option<[f32; 2]>, bool) {
        let identity = match &config.pad {
            PadRef::Player(player) => player_pads.get(*player).copied().flatten(),
            PadRef::Pad(identity) => Some(identity.as_str()),
        };
        let Some(device) = identity.and_then(|identity| find_pad(hub, identity)) else {
            return (None, false);
        };
        let pulled = config.actions().trigger.iter().any(|trigger| {
            matches!(trigger.device, TriggerDevice::AimDevice)
                && matches!(trigger.control, TriggerControl::Physical(control)
                    if device.value(control.plain()) > 0.5)
        });
        (Self::remote_aim(&mut self.trackers[2], config, device), pulled)
    }

    /// What the camera of the Wii Remote of the Zapper `config` sees, for the calibration
    /// screen, after [`Self::remote_point`] on the same frame; none without that remote.
    #[must_use]
    pub fn remote_view(
        &self,
        config: &ZapperConfig,
        hub: &dyn GamepadHub,
        player_pads: [Option<&str>; 2],
    ) -> Option<RemoteView> {
        let identity = match &config.pad {
            PadRef::Player(player) => player_pads.get(*player).copied().flatten(),
            PadRef::Pad(identity) => Some(identity.as_str()),
        };
        let state = find_pad(hub, identity?)?.wii_remote()?.state();
        Some(RemoteView {
            // Rows from the top, as the tracker has them.
            spots: state.ir.map(|spot| {
                spot.map(|point| [f32::from(point.x), 768.0 - f32::from(point.y)])
            }),
            emitters: self.trackers[2].as_ref().and_then(Tracker::emitters),
        })
    }

    /// The emitter-frame aim of `device`'s camera, scaled to [`REMOTE_POINT_SCALE`].
    fn remote_aim(
        tracker: &mut Option<Tracker>,
        config: &ZapperConfig,
        device: &dyn GamepadDevice,
    ) -> Option<[f32; 2]> {
        let remote = device.wii_remote()?;
        let state = remote.state();
        if tracker
            .as_ref()
            .is_none_or(|tracker| tracker.layout() != config.ir_layout)
        {
            *tracker = Some(Tracker::new(config.ir_layout));
        }
        let emitters = tracker
            .as_mut()?
            .follow(&state.ir, state.acceleration)?;
        let [x, y] = ir_aim::emitter_aim(config.ir_layout, emitters)?;
        Some([x * REMOTE_POINT_SCALE, y * REMOTE_POINT_SCALE])
    }

    /// The Wii Remote's camera: the emitter frame is the window, or the gun calibration takes it
    /// to the screen. A frame where too few emitters are seen keeps the last aim; the Zapper is
    /// then away from the screen at once when the aim was leaving it, after a short while
    /// otherwise ([`Departure`]).
    fn aim_remote(
        &mut self,
        port: usize,
        config: &ZapperConfig,
        calibration: Option<&GunCalibration>,
        frame: &AimFrame<'_>,
    ) -> AimTarget {
        let point = aiming_pad(config, frame)
            .and_then(|device| Self::remote_aim(&mut self.trackers[port], config, device));
        if let Some(point) = point {
            let share = match (calibration, frame.window) {
                (Some(calibration), Some([left, top, width, height]))
                    if width > 0.0 && height > 0.0 =>
                {
                    let [x, y] = calibration.apply_perspective(point);
                    [(x - left) / width, (y - top) / height]
                }
                _ => [point[0] / REMOTE_POINT_SCALE, point[1] / REMOTE_POINT_SCALE],
            };
            let share = match self.filters.get_mut(port) {
                Some(filter) if config.ir_smoothing => filter.update(share, frame.seconds),
                Some(filter) => {
                    filter.reset();
                    share
                }
                None => share,
            };
            self.sights[port] = Some(share);
            self.departures[port].seen(share, frame.seconds);
        } else {
            // The emitters were lost: the aim that comes back is taken as it is.
            self.filters[port].reset();
            self.departures[port].lost(frame.seconds);
        }
        let share = *self.sights[port].get_or_insert([0.5, 0.5]);
        AimTarget::Pointer([share[0] * frame.size[0], share[1] * frame.size[1]])
    }

    fn aim_stick(&mut self, port: usize, config: &ZapperConfig, frame: &AimFrame<'_>) -> AimTarget {
        let device = aiming_pad(config, frame);
        let axis = |which: usize| -> f32 {
            let value = device.map_or(0.0, |device| axis_value(device, config.axes[which].index));
            if config.axes[which].invert {
                -value
            } else {
                value
            }
        };
        let stick = dead_zone([axis(0), axis(1)], config.dead_zone);
        let sight = if config.mode == AimMode::StickRelative {
            // `speed` zone heights a second, the same distance both ways on screen.
            let step = config.speed * frame.seconds.clamp(0.0, 0.1);
            let aspect = match zone_rect(config.zone, frame.cut) {
                Some([_, _, width, height]) => height / width,
                None => frame.size[1] / frame.size[0].max(1.0),
            }
            .max(0.01);
            let sight = self.sights[port].get_or_insert([0.5, 0.5]);
            sight[0] = (sight[0] + stick[0] * step * aspect).clamp(0.0, 1.0);
            sight[1] = (sight[1] + stick[1] * step).clamp(0.0, 1.0);
            *sight
        } else {
            let [x, y] = square_travel(stick);
            let sight = [0.5 + x * 0.5, 0.5 + y * 0.5];
            self.sights[port] = Some(sight);
            sight
        };
        target_of(sight, config.zone, frame)
    }
}

/// Whether `config` reads a RawInput device, to aim or for one of its triggers.
#[must_use]
pub fn uses_raw_devices(config: &ZapperConfig) -> bool {
    let actions = config.actions();
    config.mode == AimMode::Raw
        || actions
            .trigger
            .iter()
            .chain(&actions.offscreen)
            .chain(actions.buttons.iter().flatten())
            .chain(actions.mat.iter().flatten())
            .chain(actions.runner.iter().flatten())
            .chain(actions.boxes.iter().flatten())
            .any(|trigger| matches!(trigger.device, TriggerDevice::Raw(_)))
}

/// The pad button the game reads a Hyper Shot's button as.
#[must_use]
pub const fn gun_button_action(button: GunButton) -> InputAction {
    match button {
        GunButton::Grenade => InputAction::B,
        GunButton::Select => InputAction::SELECT,
        GunButton::Start => InputAction::START,
        GunButton::Up => InputAction::UP,
        GunButton::Down => InputAction::DOWN,
        GunButton::Left => InputAction::LEFT,
        GunButton::Right => InputAction::RIGHT,
    }
}

/// [`ZapperAimer::gun_buttons`] over the RawInput devices `raw` gives.
pub fn gun_buttons_with(
    config: &ZapperConfig,
    frame: &AimFrame<'_>,
    raw: &mut dyn RawDevices,
) -> InputAction {
    let actions = config.actions();
    let mut held = InputAction::NONE;
    for button in GunButton::ALL {
        let pressed = actions
            .of(ZapperAction::Button(button))
            .iter()
            .any(|trigger| trigger_held(trigger, config, frame, raw));
        if pressed {
            held |= gun_button_action(button);
        }
    }
    held
}

/// The pad whose stick aims.
fn aiming_pad<'a>(config: &ZapperConfig, frame: &AimFrame<'a>) -> Option<&'a dyn GamepadDevice> {
    match &config.pad {
        PadRef::Player(player) => frame
            .player_pads
            .get(*player)
            .copied()
            .flatten()
            .and_then(|identity| find_pad(frame.hub, identity)),
        PadRef::Pad(identity) => find_pad(frame.hub, identity),
    }
}

fn find_pad<'a>(hub: &'a dyn GamepadHub, identity: &str) -> Option<&'a dyn GamepadDevice> {
    hub.devices()
        .iter()
        .find(|device| device.identity().eq_ignore_ascii_case(identity))
        .map(AsRef::as_ref)
}

/// Whether the control of `trigger` is held on its device.
fn trigger_held(
    trigger: &TriggerBinding,
    config: &ZapperConfig,
    frame: &AimFrame<'_>,
    raw: &mut dyn RawDevices,
) -> bool {
    let on_pad = |device: Option<&dyn GamepadDevice>| match trigger.control {
        TriggerControl::Physical(control) if control.is_gamepad() => device.is_some_and(|device| {
            let hotkey = frame.hotkey_held
                || frame
                    .hotkey
                    .is_some_and(|hotkey| device.is_standard() && device.value(hotkey) > 0.5);
            !hotkey && device.value(control.plain()) > 0.5
        }),
        _ => false,
    };
    let bit = |buttons: u8| match trigger.control {
        TriggerControl::Mouse(button) => buttons.checked_shr(u32::from(button)).unwrap_or(0) & 1 != 0,
        TriggerControl::Physical(_) => false,
    };
    match &trigger.device {
        TriggerDevice::AimDevice => match config.mode {
            AimMode::System => bit(frame.mouse_buttons),
            AimMode::Raw => bit(raw.state(&config.raw_device).buttons),
            AimMode::StickAbsolute | AimMode::StickRelative | AimMode::WiiRemote => {
                on_pad(aiming_pad(config, frame))
            }
        },
        TriggerDevice::PlayerPad(player) => on_pad(
            frame
                .player_pads
                .get(*player)
                .copied()
                .flatten()
                .and_then(|identity| find_pad(frame.hub, identity)),
        ),
        TriggerDevice::Pad(identity) => on_pad(find_pad(frame.hub, identity)),
        TriggerDevice::Keyboard => match trigger.control {
            TriggerControl::Physical(control) if control.is_keyboard() => frame
                .keyboard
                .is_some_and(|keyboard| keyboard.is_down(control.code)),
            _ => false,
        },
        TriggerDevice::Raw(id) => bit(raw.state(id).buttons),
        TriggerDevice::SystemMouse => bit(frame.mouse_buttons),
    }
}

/// The part of the game picture `zone` is, in NES pixels (left, top, width, height) with the
/// sides `cut` (left, top, right, bottom) left out of the visible one; none for the window.
#[must_use]
pub fn zone_rect(zone: AimZone, cut: [i32; 4]) -> Option<[f32; 4]> {
    #[allow(clippy::cast_precision_loss)] // 0 to 255
    let side = |value: i32, most: i32| value.clamp(0, most) as f32;
    match zone {
        AimZone::Window => None,
        AimZone::Picture => Some([0.0, 0.0, PICTURE[0], PICTURE[1]]),
        AimZone::Visible => {
            let (left, right) = (side(cut[0], 127), side(cut[2], 127));
            let (top, bottom) = (side(cut[1], 119), side(cut[3], 119));
            Some([
                left,
                top,
                PICTURE[0] - left - right,
                PICTURE[1] - top - bottom,
            ])
        }
    }
}

/// The NES pixel at the share `sight` (0 to 1 each way) of the zone `rect`: the first pixel at
/// 0, the last one at 1.
#[must_use]
#[allow(clippy::cast_possible_truncation)] // within the picture
pub fn zone_pixel(sight: [f32; 2], rect: [f32; 4]) -> ZapperPosition {
    let along = |share: f32, start: f32, length: f32| {
        let last = (length - 1.0).max(0.0);
        (start + (share.clamp(0.0, 1.0) * length).floor().min(last)) as i32
    };
    ZapperPosition::new(along(sight[0], rect[0], rect[2]), along(sight[1], rect[1], rect[3]))
}

/// What the sight at the share `sight` of `zone` aims at.
fn target_of(sight: [f32; 2], zone: AimZone, frame: &AimFrame<'_>) -> AimTarget {
    match zone_rect(zone, frame.cut) {
        Some(rect) => AimTarget::Pixel(zone_pixel(sight, rect)),
        None => AimTarget::Pointer([sight[0] * frame.size[0], sight[1] * frame.size[1]]),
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

/// The travel of a stick, which is round, stretched onto the square of the zone: held all the
/// way in a diagonal it reaches the corner, where its two axes only read 0.7 each. A stick
/// whose travel is already square stays within the zone.
#[must_use]
pub fn square_travel(stick: [f32; 2]) -> [f32; 2] {
    let length = stick[0].hypot(stick[1]);
    let longest = stick[0].abs().max(stick[1].abs());
    if length <= f32::EPSILON || longest <= f32::EPSILON {
        return [0.0, 0.0];
    }
    let stretch = length / longest;
    [
        (stick[0] * stretch).clamp(-1.0, 1.0),
        (stick[1] * stretch).clamp(-1.0, 1.0),
    ]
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
    fn a_round_travel_reaches_the_corners() {
        let diagonal = std::f32::consts::FRAC_1_SQRT_2;
        let [x, y] = square_travel([diagonal, -diagonal]);
        assert!((x - 1.0).abs() < 1e-5 && (y + 1.0).abs() < 1e-5, "{x} {y}");
        assert_eq!([1.0, 0.0], square_travel([1.0, 0.0]));
        assert_eq!([0.0, -0.5], square_travel([0.0, -0.5]));
        // A square gate goes no further than the edge.
        assert_eq!([1.0, 1.0], square_travel([1.0, 1.0]));
    }

    #[test]
    fn the_zones_of_the_game_picture() {
        assert_eq!(None, zone_rect(AimZone::Window, [0, 8, 0, 8]));
        assert_eq!(
            Some([0.0, 0.0, 256.0, 240.0]),
            zone_rect(AimZone::Picture, [0, 8, 0, 8])
        );
        let visible = zone_rect(AimZone::Visible, [4, 8, 12, 16]).unwrap();
        assert_eq!([4.0, 8.0, 240.0, 216.0], visible);
        assert_eq!(ZapperPosition::new(4, 8), zone_pixel([0.0, 0.0], visible));
        assert_eq!(ZapperPosition::new(243, 223), zone_pixel([1.0, 1.0], visible));
        assert_eq!(ZapperPosition::new(124, 116), zone_pixel([0.5, 0.5], visible));
    }
}
