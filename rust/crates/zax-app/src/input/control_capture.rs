//! The capture of one control of one device (lot CONTROLLER, P5): what the "Change" button of
//! the Controls window listens with. It binds nothing: it says which control was pressed, and
//! the window decides what to do with it.
//!
//! The device is chosen beforehand: the keyboard, one pad, or any connected pad of a type.
//! Whatever is held when the capture starts is ignored until it is released (Q-033), Escape
//! gives up, and so does [`CAPTURE_SECONDS`] without a control.

use zax_platform::input::{GamepadHub, Key, KeyboardDevice, PadType, PhysicalControl};

/// How long a capture waits for a control, in real seconds.
pub const CAPTURE_SECONDS: f32 = 5.0;

/// The device a capture listens to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureDevice {
    /// The keyboard: keys only (REQ-INP-012).
    Keyboard,
    /// One pad, by its identity.
    Pad(String),
    /// Any connected pad of this type.
    PadType(PadType),
    /// The connected pads filed under this type, by their identities: some is detected as
    /// another type, or a pad detected as it is filed under another.
    Pads(PadType, Vec<String>),
}

/// Where a capture stands after a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureStep {
    /// Still waiting for a control.
    Listening,
    /// This control was pressed: the capture is over.
    Captured(PhysicalControl),
    /// Escape, or the wait ran out: the capture is over and nothing changes.
    Cancelled,
}

/// The controls of `device` that are held now: the keys of the keyboard, the buttons, half-axes
/// and triggers of the pad or of every pad of the type.
#[must_use]
pub fn held_controls(
    device: &CaptureDevice,
    keyboard: Option<&dyn KeyboardDevice>,
    hub: &dyn GamepadHub,
) -> Vec<PhysicalControl> {
    let mut controls: Vec<PhysicalControl> = Vec::new();
    match device {
        CaptureDevice::Keyboard => {
            if let Some(keyboard) = keyboard {
                let mut keys: Vec<i32> = Vec::new();
                keyboard.collect_held_keys(&mut keys);
                keys.sort_unstable();
                controls.extend(keys.into_iter().map(PhysicalControl::key));
            }
        }
        CaptureDevice::Pad(identity) => {
            for pad in hub.devices() {
                if pad.identity().eq_ignore_ascii_case(identity) {
                    pad.collect_active_controls(&mut controls);
                }
            }
        }
        CaptureDevice::PadType(pad_type) => {
            for pad in hub.devices() {
                if pad.pad_type() == *pad_type {
                    pad.collect_active_controls(&mut controls);
                }
            }
        }
        CaptureDevice::Pads(_, identities) => {
            for pad in hub.devices() {
                if identities
                    .iter()
                    .any(|identity| pad.identity().eq_ignore_ascii_case(identity))
                {
                    pad.collect_active_controls(&mut controls);
                }
            }
        }
    }
    controls
}

/// One capture in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlCapture {
    device: CaptureDevice,
    held_at_start: Vec<PhysicalControl>,
    primed: bool,
    left: f32,
}

impl ControlCapture {
    /// A capture on `device`, with the whole wait ahead.
    #[must_use]
    pub const fn new(device: CaptureDevice) -> Self {
        Self {
            device,
            held_at_start: Vec::new(),
            primed: false,
            left: CAPTURE_SECONDS,
        }
    }

    /// The device listened to.
    #[must_use]
    pub const fn device(&self) -> &CaptureDevice {
        &self.device
    }

    /// The seconds left before the capture gives up.
    #[must_use]
    pub const fn seconds_left(&self) -> f32 {
        self.left
    }

    /// Looks at the devices once for the frame, `seconds` after the previous one.
    pub fn update(
        &mut self,
        seconds: f32,
        keyboard: Option<&dyn KeyboardDevice>,
        hub: &dyn GamepadHub,
    ) -> CaptureStep {
        let escape = Key::Escape.code();
        let escape_down = keyboard.is_some_and(|keyboard| keyboard.is_down(escape));
        let controls = held_controls(&self.device, keyboard, hub);
        if !self.primed {
            // The click or the key that started the capture never becomes the control.
            self.held_at_start.clone_from(&controls);
            if escape_down {
                self.held_at_start.push(PhysicalControl::key(escape));
            }
            self.primed = true;
            return CaptureStep::Listening;
        }
        let escape_held_since_start = self.held_at_start.contains(&PhysicalControl::key(escape));
        if escape_down && !escape_held_since_start {
            return CaptureStep::Cancelled;
        }
        let captured = controls
            .iter()
            .copied()
            .find(|control| !self.held_at_start.contains(control));
        // A control released since the start can be captured again.
        self.held_at_start.retain(|held| {
            controls.contains(held) || (escape_down && *held == PhysicalControl::key(escape))
        });
        if let Some(control) = captured {
            return CaptureStep::Captured(control);
        }
        self.left -= seconds.max(0.0);
        if self.left <= 0.0 {
            return CaptureStep::Cancelled;
        }
        CaptureStep::Listening
    }
}

// ------------------------------------------------------------- any device

/// What a capture of the dialog listens to on the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardCapture {
    /// Not the keyboard.
    #[default]
    Off,
    /// One key, a modifier like any other (a key of a binding set).
    Keys,
    /// One key with Control, Alt or Shift held as well (a menu shortcut): a modifier alone is
    /// never the key.
    Chords,
}

/// Which pads a capture of the dialog listens to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PadCapture {
    /// No pad.
    #[default]
    Off,
    /// One pad, by its identity.
    Pad(String),
    /// Every connected pad of this type.
    PadType(PadType),
    /// The connected pads filed under this type, by their identities (see
    /// [`CaptureDevice::Pads`]).
    Pads(PadType, Vec<String>),
    /// Every connected pad.
    Any,
}

/// What a capture of the dialog listens to (lot CONTROLLER, P5b): any device, each on its own.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptureSources {
    /// The keyboard.
    pub keyboard: KeyboardCapture,
    /// The pads.
    pub pads: PadCapture,
    /// The buttons of each `RawInput` mouse or gun.
    pub raw: bool,
    /// The buttons of the system mouse.
    pub mouse: bool,
    /// The Hotkey button of the pads: never the control captured.
    pub hotkey: Option<PhysicalControl>,
    /// Whether a control pressed while the Hotkey button is held is captured with the Hotkey
    /// (a pad shortcut); otherwise it is captured alone.
    pub combinations: bool,
}

/// The modifiers held with a captured key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeldModifiers {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

/// What a capture of the dialog received: the device, and its control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Captured {
    /// A key of the keyboard.
    Key(i32),
    /// A key with the modifiers held.
    Chord(i32, HeldModifiers),
    /// A control of a pad, with the Hotkey when it was held and combinations are captured.
    Pad {
        identity: String,
        name: String,
        control: PhysicalControl,
    },
    /// A button (0 left, 1 right, 2 middle...) of a `RawInput` device.
    Raw {
        id: String,
        name: String,
        button: u8,
    },
    /// A button of the system mouse (0 left, 1 right, 2 middle).
    Mouse(u8),
}

/// The buttons a `RawInput` device holds, for a capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawButtons {
    /// Its path.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The buttons held, a bit each (bit 0 left, 1 right, 2 middle).
    pub buttons: u8,
}

/// What a capture reads of a frame.
#[derive(Clone, Copy)]
pub struct CaptureInputs<'a> {
    /// The keyboard, if there is one.
    pub keyboard: Option<&'a dyn KeyboardDevice>,
    /// The pads.
    pub hub: &'a dyn GamepadHub,
    /// The `RawInput` devices and their buttons.
    pub raw: &'a [RawButtons],
    /// The buttons of the system mouse held, a bit each (bit 0 left, 1 right, 2 middle).
    pub mouse: u8,
}

/// Where a capture of the dialog stands after a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceStep {
    /// Still waiting.
    Listening,
    /// This was pressed: the capture is over.
    Captured(Captured),
    /// Escape, or the wait ran out.
    Cancelled,
}

/// One thing held on one device.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Signal {
    Key(i32),
    /// The pad, its control, and whether that control is the pad's Hotkey button.
    Pad(String, PhysicalControl, bool),
    Raw(String, u8),
    Mouse(u8),
}

const MODIFIER_KEYS: [Key; 6] = [
    Key::ControlLeft,
    Key::ControlRight,
    Key::AltLeft,
    Key::AltRight,
    Key::ShiftLeft,
    Key::ShiftRight,
];

fn is_modifier(code: i32) -> bool {
    MODIFIER_KEYS.iter().any(|key| key.code() == code)
}

/// A capture that listens to any device (lot CONTROLLER, P5b): the first control pressed after
/// it started, on whichever device of its sources, with the device it came from. As
/// [`ControlCapture`]: what is held at the start is ignored until released, Escape gives up, and
/// so does [`CAPTURE_SECONDS`] without a control. The Hotkey button of a pad is never the
/// control: held, it makes the next control of that pad a combination (when asked for).
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceCapture {
    sources: CaptureSources,
    held_at_start: Vec<Signal>,
    primed: bool,
    left: f32,
    hotkey_pressed: bool,
}

impl DeviceCapture {
    /// A capture on `sources`, with the whole wait ahead.
    #[must_use]
    pub const fn new(sources: CaptureSources) -> Self {
        Self {
            sources,
            held_at_start: Vec::new(),
            primed: false,
            left: CAPTURE_SECONDS,
            hotkey_pressed: false,
        }
    }

    /// What is listened to.
    #[must_use]
    pub const fn sources(&self) -> &CaptureSources {
        &self.sources
    }

    /// The seconds left before the capture gives up.
    #[must_use]
    pub const fn seconds_left(&self) -> f32 {
        self.left
    }

    /// Whether the Hotkey button of a pad was pressed during the capture: it cannot be the
    /// control, which the dialog says.
    #[must_use]
    pub const fn hotkey_pressed(&self) -> bool {
        self.hotkey_pressed
    }

    fn listens_to(&self, pad: &dyn zax_platform::input::GamepadDevice) -> bool {
        match &self.sources.pads {
            PadCapture::Off => false,
            PadCapture::Pad(identity) => pad.identity().eq_ignore_ascii_case(identity),
            PadCapture::PadType(pad_type) => pad.pad_type() == *pad_type,
            PadCapture::Pads(_, identities) => identities
                .iter()
                .any(|identity| pad.identity().eq_ignore_ascii_case(identity)),
            PadCapture::Any => true,
        }
    }

    fn signals(&self, inputs: &CaptureInputs<'_>, every_key: bool) -> Vec<Signal> {
        let mut signals = Vec::new();
        if every_key || self.sources.keyboard != KeyboardCapture::Off {
            if let Some(keyboard) = inputs.keyboard {
                let mut keys: Vec<i32> = Vec::new();
                keyboard.collect_held_keys(&mut keys);
                keys.sort_unstable();
                signals.extend(keys.into_iter().map(Signal::Key));
            }
        }
        let mut controls: Vec<PhysicalControl> = Vec::new();
        for pad in inputs.hub.devices() {
            if !self.listens_to(pad.as_ref()) {
                continue;
            }
            controls.clear();
            pad.collect_active_controls(&mut controls);
            for control in &controls {
                // The Hotkey button is one of a pad with a mapping (a raw index means nothing).
                let hotkey = pad.is_standard() && Some(control.plain()) == self.sources.hotkey;
                let signal = Signal::Pad(pad.identity().to_owned(), control.plain(), hotkey);
                if !signals.contains(&signal) {
                    signals.push(signal);
                }
            }
        }
        if self.sources.raw {
            for device in inputs.raw {
                for button in (0..8).filter(|bit| device.buttons & (1 << bit) != 0) {
                    signals.push(Signal::Raw(device.id.clone(), button));
                }
            }
        }
        if self.sources.mouse {
            for button in (0..8).filter(|bit| inputs.mouse & (1 << bit) != 0) {
                signals.push(Signal::Mouse(button));
            }
        }
        signals
    }

    const fn is_hotkey(signal: &Signal) -> bool {
        matches!(signal, Signal::Pad(_, _, true))
    }

    /// Looks at the devices once for the frame, `seconds` after the previous one.
    pub fn update(&mut self, seconds: f32, inputs: &CaptureInputs<'_>) -> DeviceStep {
        let escape = Key::Escape.code();
        let down = |key: Key| {
            inputs
                .keyboard
                .is_some_and(|keyboard| keyboard.is_down(key.code()))
        };
        let escape_down = down(Key::Escape);
        let modifiers = HeldModifiers {
            control: down(Key::ControlLeft) || down(Key::ControlRight),
            alt: down(Key::AltLeft) || down(Key::AltRight),
            shift: down(Key::ShiftLeft) || down(Key::ShiftRight),
        };
        let chords = self.sources.keyboard == KeyboardCapture::Chords;
        let any_modifier = modifiers != HeldModifiers::default();
        let signals = self.signals(inputs, false);
        if !self.primed {
            // The click or the key that started the capture never becomes the control.
            self.held_at_start.clone_from(&signals);
            if escape_down && !self.held_at_start.contains(&Signal::Key(escape)) {
                self.held_at_start.push(Signal::Key(escape));
            }
            self.primed = true;
            return DeviceStep::Listening;
        }
        let escape_fresh = escape_down && !self.held_at_start.contains(&Signal::Key(escape));
        // Escape alone gives up; with a modifier it is the key of a menu shortcut.
        if escape_fresh && !(chords && any_modifier) {
            return DeviceStep::Cancelled;
        }
        let hotkey_held = |identity: &str| {
            signals
                .iter()
                .any(|signal| matches!(signal, Signal::Pad(own, _, true) if own == identity))
        };
        let fresh = signals
            .iter()
            .filter(|signal| !self.held_at_start.contains(signal))
            .filter(|signal| !Self::is_hotkey(signal))
            .find(|signal| !(chords && matches!(signal, Signal::Key(code) if is_modifier(*code))))
            .cloned();
        let waiting_hotkey = signals
            .iter()
            .any(|signal| Self::is_hotkey(signal) && !self.held_at_start.contains(signal));
        self.hotkey_pressed |= waiting_hotkey;
        // A control released since the start can be captured again.
        self.held_at_start
            .retain(|held| signals.contains(held) || (escape_down && *held == Signal::Key(escape)));
        if let Some(signal) = fresh {
            return DeviceStep::Captured(match signal {
                Signal::Key(code) if chords => Captured::Chord(code, modifiers),
                Signal::Key(code) => Captured::Key(code),
                Signal::Pad(identity, control, _) => {
                    let combined = self.sources.combinations && hotkey_held(&identity);
                    let name = inputs
                        .hub
                        .devices()
                        .iter()
                        .find(|pad| pad.identity() == identity)
                        .map_or_else(|| identity.clone(), |pad| pad.display_name().to_owned());
                    Captured::Pad {
                        identity,
                        name,
                        control: control.with_hotkey(combined),
                    }
                }
                Signal::Raw(id, button) => {
                    let name = inputs
                        .raw
                        .iter()
                        .find(|device| device.id == id)
                        .map_or_else(|| id.clone(), |device| device.name.clone());
                    Captured::Raw { id, name, button }
                }
                Signal::Mouse(button) => Captured::Mouse(button),
            });
        }
        // Half a combination (the Hotkey, a modifier) is not idleness.
        if !(waiting_hotkey || (chords && any_modifier)) {
            self.left -= seconds.max(0.0);
        }
        if self.left <= 0.0 {
            return DeviceStep::Cancelled;
        }
        DeviceStep::Listening
    }

    /// Whether what the capture received (`captured`) is still held: the control that ended a
    /// capture must not act elsewhere before it is released.
    #[must_use]
    pub fn still_held(&self, captured: &Captured, inputs: &CaptureInputs<'_>) -> bool {
        let signals = self.signals(inputs, true);
        match captured {
            Captured::Key(code) | Captured::Chord(code, _) => signals.contains(&Signal::Key(*code)),
            Captured::Pad {
                identity, control, ..
            } => signals.iter().any(|signal| {
                matches!(signal, Signal::Pad(own, held, _) if own == identity && *held == control.plain())
            }),
            Captured::Raw { id, button, .. } => signals.contains(&Signal::Raw(id.clone(), *button)),
            Captured::Mouse(button) => signals.contains(&Signal::Mouse(*button)),
        }
    }
}
