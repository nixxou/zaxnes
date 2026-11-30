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
