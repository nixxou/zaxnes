//! What turns the Arkanoid paddle's knob (owner request, 2026-12-09), one of three things:
//! the analog triggers of player one's pad (the default: R2 turns it one way and L2 the other,
//! the deeper the faster; in the paddle's games those triggers are the paddle's, a shortcut on
//! them moves to Hotkey + trigger), an axis of a pad or joystick the player picks (a rotary
//! sensor seen as a one-axis joystick: where the axis is, is where the knob is), or a `RawInput`
//! mouse the player picks (its movement turns the knob).

use zax_platform::input::{standard_gamepad, PhysicalControl};

/// What turns the knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KnobSource {
    /// Player one's L2 and R2, as deep as they are pressed.
    #[default]
    Triggers,
    /// An axis of a pad or joystick.
    Axis,
    /// A `RawInput` mouse's movement.
    Raw,
}

impl KnobSource {
    /// Every one, in the order of the interface.
    pub const ALL: [Self; 3] = [Self::Triggers, Self::Axis, Self::Raw];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Triggers => "triggers",
            Self::Axis => "axis",
            Self::Raw => "raw",
        }
    }

    /// The source a persisted name stands for.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.key() == text)
    }
}

/// The knob's speed with a trigger pressed all the way, in whole travels a second: its range.
pub const SPEED_RANGE: (f32, f32) = (0.3, 4.0);

/// What turns the paddle's knob, and how.
#[derive(Debug, Clone, PartialEq)]
pub struct PaddleConfig {
    /// What turns it.
    pub source: KnobSource,
    /// With [`KnobSource::Triggers`]: whole travels a second with a trigger all the way down.
    pub speed: f32,
    /// With [`KnobSource::Axis`]: the pad or joystick, by its identity; empty for the pad of
    /// player one.
    pub axis_device: String,
    /// With [`KnobSource::Axis`]: its axis ([`crate::input::zapper_config::axis_value`]'s
    /// numbering), and whether it is turned round.
    pub axis: i32,
    pub invert: bool,
    /// With [`KnobSource::Raw`]: the mouse, by its `RawInput` path; empty for every mouse.
    pub raw_device: String,
    /// With [`KnobSource::Raw`]: how far a count turns the knob, in 160ths of its travel (the
    /// game's own steps).
    pub raw_speed: f32,
}

impl Default for PaddleConfig {
    fn default() -> Self {
        Self {
            source: KnobSource::Triggers,
            speed: 1.5,
            axis_device: String::new(),
            axis: 0,
            invert: false,
            raw_device: String::new(),
            raw_speed: 1.0,
        }
    }
}

/// The range of [`PaddleConfig::raw_speed`].
pub const RAW_SPEED_RANGE: (f32, f32) = (0.1, 4.0);

impl PaddleConfig {
    /// The speed brought within its range.
    #[must_use]
    pub fn clamped(self) -> Self {
        let speed = if self.speed.is_finite() {
            self.speed.clamp(SPEED_RANGE.0, SPEED_RANGE.1)
        } else {
            Self::default().speed
        };
        let raw_speed = if self.raw_speed.is_finite() {
            self.raw_speed.clamp(RAW_SPEED_RANGE.0, RAW_SPEED_RANGE.1)
        } else {
            Self::default().raw_speed
        };
        Self {
            speed,
            raw_speed,
            axis: self.axis.max(0),
            ..self
        }
    }
}

/// The triggers that turn the knob: L2 turns it towards 0, R2 towards 1.
#[must_use]
pub fn knob_triggers() -> [PhysicalControl; 2] {
    [
        PhysicalControl::trigger(standard_gamepad::LEFT_TRIGGER),
        PhysicalControl::trigger(standard_gamepad::RIGHT_TRIGGER),
    ]
}

/// The paddle's button on player one's pad with [`KnobSource::Triggers`]: A.
#[must_use]
pub fn knob_button() -> PhysicalControl {
    PhysicalControl::button(standard_gamepad::SOUTH)
}

/// The pad controls the paddle takes on the pad of `player` in its games: L2 and R2, for player
/// one with [`KnobSource::Triggers`].
#[must_use]
pub fn taken_controls(config: &PaddleConfig, player: Option<usize>) -> Vec<PhysicalControl> {
    if config.source != KnobSource::Triggers || player != Some(0) {
        return Vec::new();
    }
    knob_triggers().to_vec()
}

/// The knob, 0 to 1, of an axis reading `value` (-1 to 1).
#[must_use]
pub fn knob_of_axis(value: f32, invert: bool) -> f32 {
    let value = if invert { -value } else { value };
    if value.is_finite() {
        f32::midpoint(value, 1.0).clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// The knob after a mouse moved `counts` to the right, at `raw_speed` 160ths of its travel a
/// count, from `knob`.
#[must_use]
pub fn moved(knob: f32, counts: i32, raw_speed: f32) -> f32 {
    #[allow(clippy::cast_precision_loss)] // a frame's counts
    let knob = knob + counts as f32 * raw_speed / 160.0;
    if knob.is_finite() {
        knob.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// The knob after `seconds` with L2 at `left` and R2 at `right` (0 to 1), from `knob`.
#[must_use]
pub fn turned(knob: f32, left: f32, right: f32, speed: f32, seconds: f32) -> f32 {
    let push = (right.clamp(0.0, 1.0) - left.clamp(0.0, 1.0)) * speed * seconds.max(0.0);
    let knob = knob + push;
    if knob.is_finite() {
        knob.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_triggers_turn_the_knob_as_deep_as_they_are_pressed() {
        // R2 all the way for half a second at 1.5 travels a second: three quarters across.
        assert!((turned(0.0, 0.0, 1.0, 1.5, 0.5) - 0.75).abs() < 1e-6);
        // Half pressed: half as fast; L2 the other way; both cancel.
        assert!((turned(0.5, 0.0, 0.5, 1.0, 0.2) - 0.6).abs() < 1e-6);
        assert!((turned(0.5, 1.0, 0.0, 1.0, 0.2) - 0.3).abs() < 1e-6);
        assert!((turned(0.5, 1.0, 1.0, 1.0, 0.2) - 0.5).abs() < 1e-6);
        // Held at the ends.
        assert!((turned(0.9, 0.0, 1.0, 4.0, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_triggers_are_taken_on_player_ones_pad_only() {
        let config = PaddleConfig::default();
        assert_eq!(knob_triggers().to_vec(), taken_controls(&config, Some(0)));
        assert!(taken_controls(&config, Some(1)).is_empty());
        let axis = PaddleConfig { source: KnobSource::Axis, ..config };
        assert!(taken_controls(&axis, Some(0)).is_empty());
    }

    #[test]
    fn an_axis_and_a_mouse_turn_the_knob() {
        assert!((knob_of_axis(-1.0, false)).abs() < 1e-6);
        assert!((knob_of_axis(0.0, false) - 0.5).abs() < 1e-6);
        assert!((knob_of_axis(1.0, true)).abs() < 1e-6);
        assert!((moved(0.5, 16, 1.0) - 0.6).abs() < 1e-6);
        assert!((moved(0.5, -1000, 1.0)).abs() < 1e-6);
    }
}
