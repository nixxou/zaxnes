//! What turns the Arkanoid paddle's knob (owner request, 2026-12-09): by default the analog
//! triggers of player one's pad, R2 turning it one way and L2 the other, the deeper the faster;
//! in the paddle's games those triggers are the paddle's, a shortcut on them moves to Hotkey +
//! trigger. The alternative is the paddle's aim as set in its tab (the pointer, a stick, a
//! rotary sensor, a Wii Remote).

use zax_platform::input::{standard_gamepad, PhysicalControl};

/// What turns the knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KnobSource {
    /// Player one's L2 and R2, as deep as they are pressed.
    #[default]
    Triggers,
    /// The paddle's aim, as set in its tab.
    Aim,
}

impl KnobSource {
    /// Every one, in the order of the interface.
    pub const ALL: [Self; 2] = [Self::Triggers, Self::Aim];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Triggers => "triggers",
            Self::Aim => "aim",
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

/// What turns the paddle's knob, and how fast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaddleConfig {
    /// What turns it.
    pub source: KnobSource,
    /// With [`KnobSource::Triggers`]: whole travels a second with a trigger all the way down.
    pub speed: f32,
}

impl Default for PaddleConfig {
    fn default() -> Self {
        Self {
            source: KnobSource::Triggers,
            speed: 1.5,
        }
    }
}

impl PaddleConfig {
    /// The speed brought within its range.
    #[must_use]
    pub fn clamped(self) -> Self {
        let speed = if self.speed.is_finite() {
            self.speed.clamp(SPEED_RANGE.0, SPEED_RANGE.1)
        } else {
            Self::default().speed
        };
        Self { speed, ..self }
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
pub fn taken_controls(config: PaddleConfig, player: Option<usize>) -> Vec<PhysicalControl> {
    if config.source != KnobSource::Triggers || player != Some(0) {
        return Vec::new();
    }
    knob_triggers().to_vec()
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
        assert_eq!(knob_triggers().to_vec(), taken_controls(config, Some(0)));
        assert!(taken_controls(config, Some(1)).is_empty());
        let aim = PaddleConfig { source: KnobSource::Aim, ..config };
        assert!(taken_controls(aim, Some(0)).is_empty());
    }
}
