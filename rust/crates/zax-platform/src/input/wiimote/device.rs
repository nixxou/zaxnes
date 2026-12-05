//! A Wii Remote as one of the program's pads (lot WIIMOTE, W2): its buttons, its extension's
//! sticks and triggers on the standard numbering, its player lights, and the reports carried by
//! the Windows HID path.
//!
//! The standard numbering, by how the remote is held:
//! - **alone**, sideways as a NES pad (the d-pad on the left): the d-pad turned a quarter, 1 the
//!   bottom face button, 2 the right one, A the top one, B the left one;
//! - **with a Nunchuk**, upright: the Nunchuk's stick the left stick, C the left bumper, Z the
//!   left trigger, A the bottom face button, B the right one, 1 the left one, 2 the top one;
//! - **with a Classic Controller**: its own buttons, sticks and triggers (A right, B bottom, X top,
//!   Y left, ZL/ZR the bumpers, L/R the triggers).
//!
//! Minus is Back, Plus is Start and Home is Guide in every case.

use std::borrow::Cow;
use std::time::Instant;

use super::extension::{classic_buttons as cb, Classic, Nunchuk, NunchukCalibration};
use super::report::buttons as rb;
use super::session::{ExtensionState, Remote, RemoteState};
use super::windows_hid::{Found, HidRemote};
use super::PRODUCT_REMOTE_TR;
use crate::input::control::{standard_gamepad as pad, PhysicalControl, PhysicalControlKind};
use crate::input::devices::GamepadDevice;
use crate::input::{calibration, PadFacts, PadType};

/// What the remote holds, on the standard numbering.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mapped {
    /// The buttons held, bit `1 << code` for each standard button code.
    pub buttons: u32,
    /// The four stick axes, -1 to 1, Y up.
    pub axes: [f32; 4],
    /// The two triggers, 0 to 1.
    pub triggers: [f32; 2],
}

impl Mapped {
    fn press(&mut self, code: i32, held: bool) {
        if held {
            self.buttons |= 1 << code;
        }
    }

    /// Whether the standard button `code` is held.
    #[must_use]
    pub const fn is_down(&self, code: i32) -> bool {
        code >= 0 && code < 32 && self.buttons & (1 << code) != 0
    }
}

/// How a remote without an extension is held, which says where its d-pad's up is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hold {
    /// Pointing while its camera sees the emitters, sideways otherwise. The accelerometer cannot
    /// tell the two apart (the buttons face up in both): the camera can.
    #[default]
    Auto,
    /// Sideways, as a NES pad: the d-pad on the left, turned a quarter.
    Sideways,
    /// Pointing at the screen: the d-pad as it is printed.
    Pointing,
}

impl Hold {
    /// Every way, in the order they are offered.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Sideways, Self::Pointing];

    /// The name the settings keep.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Sideways => "sideways",
            Self::Pointing => "pointing",
        }
    }

    /// The way of the name `key`; the automatic one for anything else.
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|hold| hold.key() == key)
            .unwrap_or_default()
    }
}

/// How long after its camera last saw an emitter a remote is still taken as pointing, in
/// seconds: a shot off the screen does not turn the d-pad.
const POINTING_KEPT: f32 = 1.5;

/// The remote's state on the standard numbering, held sideways when it is alone.
#[must_use]
pub fn map(state: &RemoteState) -> Mapped {
    map_held(state, false)
}

/// The remote's state on the standard numbering; alone, its d-pad is as printed when it is
/// `pointing` and turned a quarter otherwise. The face buttons keep their numbers either way,
/// so that what is bound to them stays bound.
#[must_use]
pub fn map_held(state: &RemoteState, pointing: bool) -> Mapped {
    let mut mapped = Mapped::default();
    let held = |bit: u16| state.buttons & bit != 0;
    mapped.press(pad::BACK, held(rb::MINUS));
    mapped.press(pad::START, held(rb::PLUS));
    mapped.press(pad::GUIDE, held(rb::HOME));
    match state.extension {
        Some(ExtensionState::Nunchuk(calibration, nunchuk)) => {
            upright(&mut mapped, state.buttons);
            add_nunchuk(&mut mapped, &calibration, &nunchuk);
        }
        Some(ExtensionState::Classic(_, classic)) => add_classic(&mut mapped, classic),
        _ => sideways(&mut mapped, state.buttons, pointing),
    }
    mapped
}

fn sideways(mapped: &mut Mapped, buttons: u16, pointing: bool) {
    let held = |bit: u16| buttons & bit != 0;
    if pointing {
        mapped.press(pad::D_PAD_UP, held(rb::UP));
        mapped.press(pad::D_PAD_DOWN, held(rb::DOWN));
        mapped.press(pad::D_PAD_LEFT, held(rb::LEFT));
        mapped.press(pad::D_PAD_RIGHT, held(rb::RIGHT));
    } else {
        // The remote's up points to the player's left.
        mapped.press(pad::D_PAD_LEFT, held(rb::UP));
        mapped.press(pad::D_PAD_RIGHT, held(rb::DOWN));
        mapped.press(pad::D_PAD_DOWN, held(rb::LEFT));
        mapped.press(pad::D_PAD_UP, held(rb::RIGHT));
    }
    mapped.press(pad::SOUTH, held(rb::ONE));
    mapped.press(pad::EAST, held(rb::TWO));
    mapped.press(pad::NORTH, held(rb::A));
    mapped.press(pad::WEST, held(rb::B));
}

fn upright(mapped: &mut Mapped, buttons: u16) {
    let held = |bit: u16| buttons & bit != 0;
    mapped.press(pad::D_PAD_UP, held(rb::UP));
    mapped.press(pad::D_PAD_DOWN, held(rb::DOWN));
    mapped.press(pad::D_PAD_LEFT, held(rb::LEFT));
    mapped.press(pad::D_PAD_RIGHT, held(rb::RIGHT));
    mapped.press(pad::SOUTH, held(rb::A));
    mapped.press(pad::EAST, held(rb::B));
    mapped.press(pad::WEST, held(rb::ONE));
    mapped.press(pad::NORTH, held(rb::TWO));
}

/// `raw` on -1 to 1 between `low`, `centre` and `high`, each side on its own span.
fn stick_axis(raw: u8, low: u8, centre: u8, high: u8) -> f32 {
    let (raw, low, centre, high) = (
        f32::from(raw),
        f32::from(low),
        f32::from(centre),
        f32::from(high),
    );
    let span = if raw >= centre {
        high - centre
    } else {
        centre - low
    };
    if span < 1.0 {
        return 0.0;
    }
    ((raw - centre) / span).clamp(-1.0, 1.0)
}

fn add_nunchuk(mapped: &mut Mapped, calibration: &NunchukCalibration, nunchuk: &Nunchuk) {
    let [x_max, x_min, x_centre] = calibration.stick_x;
    let [y_max, y_min, y_centre] = calibration.stick_y;
    mapped.axes[0] = stick_axis(nunchuk.stick[0], x_min, x_centre, x_max);
    mapped.axes[1] = stick_axis(nunchuk.stick[1], y_min, y_centre, y_max);
    mapped.press(pad::LEFT_BUMPER, nunchuk.c);
    mapped.triggers[0] = if nunchuk.z { 1.0 } else { 0.0 };
}

fn add_classic(mapped: &mut Mapped, classic: Classic) {
    let held = |bit: u16| classic.buttons & bit != 0;
    mapped.press(pad::D_PAD_UP, held(cb::UP));
    mapped.press(pad::D_PAD_DOWN, held(cb::DOWN));
    mapped.press(pad::D_PAD_LEFT, held(cb::LEFT));
    mapped.press(pad::D_PAD_RIGHT, held(cb::RIGHT));
    mapped.press(pad::EAST, held(cb::A));
    mapped.press(pad::SOUTH, held(cb::B));
    mapped.press(pad::NORTH, held(cb::X));
    mapped.press(pad::WEST, held(cb::Y));
    mapped.press(pad::LEFT_BUMPER, held(cb::ZL));
    mapped.press(pad::RIGHT_BUMPER, held(cb::ZR));
    mapped.press(pad::BACK, held(cb::MINUS));
    mapped.press(pad::START, held(cb::PLUS));
    mapped.press(pad::GUIDE, held(cb::HOME));
    mapped.axes = [
        stick_axis(classic.left[0], 0, 32, 63),
        stick_axis(classic.left[1], 0, 32, 63),
        stick_axis(classic.right[0], 0, 16, 31),
        stick_axis(classic.right[1], 0, 16, 31),
    ];
    // A trigger fully pressed clicks: it counts as fully travelled.
    mapped.triggers = [
        if held(cb::L) {
            1.0
        } else {
            f32::from(classic.triggers[0]) / 31.0
        },
        if held(cb::R) {
            1.0
        } else {
            f32::from(classic.triggers[1]) / 31.0
        },
    ];
}

/// The other axis of the stick `axis` belongs to.
const fn paired(axis: i32) -> i32 {
    match axis {
        pad::LEFT_STICK_X => pad::LEFT_STICK_Y,
        pad::LEFT_STICK_Y => pad::LEFT_STICK_X,
        pad::RIGHT_STICK_X => pad::RIGHT_STICK_Y,
        _ => pad::RIGHT_STICK_X,
    }
}

/// The value of `control` in `mapped`, as [`GamepadDevice::value`] gives it.
#[must_use]
pub fn value(mapped: &Mapped, control: PhysicalControl) -> f32 {
    let axis = |index: i32| {
        usize::try_from(index)
            .ok()
            .and_then(|index| mapped.axes.get(index).copied())
            .unwrap_or(0.0)
    };
    match control.kind {
        PhysicalControlKind::Button => f32::from(u8::from(mapped.is_down(control.code))),
        PhysicalControlKind::Axis => calibration::half_axis(
            axis(control.code),
            axis(paired(control.code)),
            control.direction,
        ),
        PhysicalControlKind::Trigger => usize::try_from(control.code)
            .ok()
            .and_then(|index| mapped.triggers.get(index))
            .map_or(0.0, |travel| calibration::trigger(*travel)),
        PhysicalControlKind::Key | PhysicalControlKind::None => 0.0,
    }
}

/// Every control of `mapped` pressed now, as [`GamepadDevice::collect_active_controls`] gives
/// them.
pub fn collect_active(mapped: &Mapped, controls: &mut Vec<PhysicalControl>) {
    for button in 0..pad::BUTTON_COUNT {
        if mapped.is_down(button) {
            controls.push(PhysicalControl::button(button));
        }
    }
    for axis in 0..pad::AXIS_COUNT {
        for direction in [1, -1] {
            let half = PhysicalControl::axis(axis, direction);
            if calibration::is_pressed(value(mapped, half)) {
                controls.push(half);
            }
        }
    }
    for trigger in 0..pad::TRIGGER_COUNT {
        let control = PhysicalControl::trigger(trigger);
        if calibration::is_pressed(value(mapped, control)) {
            controls.push(control);
        }
    }
}

/// What carries a remote's reports: the Windows HID path, or the passthrough's adapter.
pub trait RemoteLink: std::fmt::Debug {
    /// The input reports that came since the last call, report id first.
    fn read_reports(&mut self, reports: &mut Vec<Vec<u8>>);
    /// Sends an output report, report id first; whether it went.
    fn write(&mut self, report: &[u8]) -> bool;
    /// Whether the remote is gone.
    fn is_lost(&self) -> bool;
}

impl RemoteLink for HidRemote {
    fn read_reports(&mut self, reports: &mut Vec<Vec<u8>>) {
        Self::read_reports(self, reports);
    }

    fn write(&mut self, report: &[u8]) -> bool {
        Self::write(self, report)
    }

    fn is_lost(&self) -> bool {
        Self::is_lost(self)
    }
}

/// A Wii Remote the program drives itself, over the Windows HID path or the passthrough.
#[derive(Debug)]
pub struct WiimoteDevice {
    hid: Box<dyn RemoteLink>,
    remote: Remote,
    path: String,
    name: String,
    facts: PadFacts,
    mapped: Mapped,
    last: Instant,
    reports: Vec<Vec<u8>>,
    hold: Hold,
    /// How long ago the camera last saw an emitter, in seconds; none: never.
    unseen: Option<f32>,
}

impl WiimoteDevice {
    /// Opens the remote Windows found.
    #[must_use]
    pub fn open(found: &Found) -> Option<Self> {
        let hid = HidRemote::open(&found.path)?;
        let name = if found.product == PRODUCT_REMOTE_TR {
            "Wii Remote Plus"
        } else {
            "Wii Remote"
        };
        Some(Self::over(
            Box::new(hid),
            name,
            Some(found.product),
            &found.path,
        ))
    }

    /// A remote whose reports `link` carries, named `name` and told apart by `path`.
    #[must_use]
    pub fn over(link: Box<dyn RemoteLink>, name: &str, product: Option<u16>, path: &str) -> Self {
        let name = name.to_owned();
        let mut facts = PadFacts::basic(&name, true, PadType::WiiRemote);
        facts.vendor = Some(super::VENDOR_NINTENDO);
        facts.product = product;
        facts.path = Some(path.to_owned());
        let mut device = Self {
            hid: link,
            remote: Remote::new(),
            path: path.to_owned(),
            name,
            facts,
            mapped: Mapped::default(),
            last: Instant::now(),
            reports: Vec::new(),
            hold: Hold::Auto,
            unseen: None,
        };
        device.flush();
        device
    }

    /// The device path it was opened at.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The remote's state machine: its reports, its camera.
    #[must_use]
    pub const fn remote(&self) -> &Remote {
        &self.remote
    }

    fn flush(&mut self) {
        for output in self.remote.take_output() {
            self.hid.write(&output);
        }
    }
}

impl GamepadDevice for WiimoteDevice {
    fn identity(&self) -> &str {
        &self.name
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn is_standard(&self) -> bool {
        true
    }

    fn pad_type(&self) -> PadType {
        PadType::WiiRemote
    }

    fn facts(&self) -> Cow<'_, PadFacts> {
        Cow::Borrowed(&self.facts)
    }

    fn value(&self, control: PhysicalControl) -> f32 {
        value(&self.mapped, control)
    }

    fn collect_active_controls(&self, controls: &mut Vec<PhysicalControl>) {
        collect_active(&self.mapped, controls);
    }

    /// The four player lights stand in for a colour: the player's own light.
    fn has_light(&self) -> bool {
        true
    }

    fn set_light(&mut self, _color: [u8; 3], player: Option<u32>) {
        let lights = player.map_or(0, |player| 1u8 << player.min(3));
        self.remote.set_leds(lights);
        self.flush();
    }

    fn update(&mut self) {
        let now = Instant::now();
        let seconds = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        self.reports.clear();
        self.hid.read_reports(&mut self.reports);
        for report in std::mem::take(&mut self.reports) {
            self.remote.feed(&report);
        }
        self.remote.tick(seconds);
        self.flush();
        let state = self.remote.state();
        self.unseen = if state.ir.iter().any(Option::is_some) {
            Some(0.0)
        } else {
            self.unseen.map(|unseen| unseen + seconds)
        };
        let pointing = match self.hold {
            Hold::Auto => self.unseen.is_some_and(|unseen| unseen <= POINTING_KEPT),
            Hold::Sideways => false,
            Hold::Pointing => true,
        };
        self.mapped = map_held(state, pointing);
    }

    fn is_lost(&self) -> bool {
        self.hid.is_lost()
    }

    fn wii_remote(&self) -> Option<&Remote> {
        Some(&self.remote)
    }

    fn set_ir_camera(&mut self, level: Option<usize>) {
        self.remote.set_camera(level);
        self.flush();
    }

    fn set_wii_hold(&mut self, hold: Hold) {
        self.hold = hold;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::wiimote::extension::Kind;

    #[test]
    fn pointing_the_d_pad_is_as_printed_and_the_buttons_keep_their_numbers() {
        let state = RemoteState {
            buttons: rb::UP | rb::ONE | rb::B,
            ..RemoteState::default()
        };
        let sideways = map_held(&state, false);
        let pointing = map_held(&state, true);
        assert!(sideways.is_down(pad::D_PAD_LEFT));
        assert!(pointing.is_down(pad::D_PAD_UP));
        assert!(!pointing.is_down(pad::D_PAD_LEFT));
        for mapped in [sideways, pointing] {
            assert!(mapped.is_down(pad::SOUTH));
            assert!(mapped.is_down(pad::WEST));
        }
        assert_eq!(Hold::Pointing, Hold::from_key("pointing"));
        assert_eq!(Hold::Auto, Hold::from_key("something else"));
    }

    #[test]
    fn alone_the_remote_is_a_sideways_nes_pad() {
        let state = RemoteState {
            buttons: rb::UP | rb::TWO | rb::HOME,
            ..RemoteState::default()
        };
        let mapped = map(&state);
        assert!(mapped.is_down(pad::D_PAD_LEFT));
        assert!(mapped.is_down(pad::EAST));
        assert!(mapped.is_down(pad::GUIDE));
        assert!(!mapped.is_down(pad::D_PAD_UP));
        let mut active = Vec::new();
        collect_active(&mapped, &mut active);
        assert_eq!(active.len(), 3);
    }

    #[test]
    fn the_nunchuk_and_the_classic_have_sticks_and_triggers() {
        let calibration = NunchukCalibration::default();
        let nunchuk = Nunchuk {
            stick: [0xe0, 0x80],
            accelerometer: [512; 3],
            c: true,
            z: true,
        };
        let state = RemoteState {
            buttons: rb::A | rb::UP,
            extension: Some(ExtensionState::Nunchuk(calibration, nunchuk)),
            ..RemoteState::default()
        };
        let mapped = map(&state);
        assert!(mapped.is_down(pad::SOUTH) && mapped.is_down(pad::D_PAD_UP));
        assert!(mapped.is_down(pad::LEFT_BUMPER));
        assert!((mapped.axes[0] - 1.0).abs() < 1e-6);
        assert!(value(&mapped, PhysicalControl::axis(pad::LEFT_STICK_X, 1)) > 0.9);
        assert!(value(&mapped, PhysicalControl::trigger(pad::LEFT_TRIGGER)) > 0.9);

        let classic = Classic {
            left: [32, 63],
            right: [16, 16],
            triggers: [0, 15],
            buttons: cb::A | cb::ZR | cb::L,
        };
        let state = RemoteState {
            extension: Some(ExtensionState::Classic(Kind::Classic, classic)),
            ..RemoteState::default()
        };
        let mapped = map(&state);
        assert!(mapped.is_down(pad::EAST) && mapped.is_down(pad::RIGHT_BUMPER));
        assert!((mapped.axes[1] - 1.0).abs() < 1e-6);
        assert!((mapped.triggers[0] - 1.0).abs() < 1e-6);
        assert!((mapped.triggers[1] - 15.0 / 31.0).abs() < 1e-6);
    }
}
