//! The Coconuts pachinko controller (Pachinko Daisakusen, Pachio-kun 4 and 5): a pad with a lever
//! the player pulls to launch the balls, on the Famicom's expansion port. Owner request: no tab
//! of its own, it lives in the Arkanoid paddle's, whose knob is the other analog accessory. Its
//! pad is player one's; its lever is read as [`LeverSource`] says.

use zax_platform::input::{standard_gamepad, PhysicalControl};

/// What pulls the lever.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LeverSource {
    /// Player one's right trigger, as deep as it is pressed; the paddle's button pulls it all
    /// the way (a key, a mouse button). In those games the trigger is the lever's: a shortcut
    /// on it moves to Hotkey + trigger.
    #[default]
    Trigger,
    /// The paddle's knob, set in the paddle's tab (a rotary sensor, the mouse, a stick).
    Knob,
}

impl LeverSource {
    /// Every one, in the order of the interface.
    pub const ALL: [Self; 2] = [Self::Trigger, Self::Knob];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Trigger => "trigger",
            Self::Knob => "knob",
        }
    }

    /// The source a persisted name stands for.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.key() == text)
    }
}

/// Whether the pachinko controller is plugged in the games made for it, and what pulls its
/// lever.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PachinkoConfig {
    /// Plugged in the games the game database names it for (else the pads play alone).
    pub off: bool,
    /// What pulls the lever.
    pub lever: LeverSource,
}

/// The control of player one's pad the lever takes with [`LeverSource::Trigger`].
#[must_use]
pub fn lever_trigger() -> PhysicalControl {
    PhysicalControl::trigger(standard_gamepad::RIGHT_TRIGGER)
}

/// The pad controls the pachinko controller takes on the pad of `player` in a game made for it:
/// its right trigger, for player one with [`LeverSource::Trigger`].
#[must_use]
pub fn taken_controls(config: PachinkoConfig, player: Option<usize>) -> Vec<PhysicalControl> {
    if config.off || config.lever != LeverSource::Trigger || player != Some(0) {
        return Vec::new();
    }
    vec![lever_trigger()]
}

/// The lever, 0 to [`zax_nes::input::PACHINKO_LEVER_MAX`], for a pull of `pull` (0 to 1).
#[must_use]
pub fn lever_of(pull: f32) -> u8 {
    let pull = if pull.is_finite() { pull.clamp(0.0, 1.0) } else { 0.0 };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 99
    let lever = (pull * f32::from(zax_nes::input::PACHINKO_LEVER_MAX)).round() as u8;
    lever
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pull_becomes_the_levers_byte() {
        assert_eq!(0, lever_of(0.0));
        assert_eq!(99, lever_of(1.0));
        assert_eq!(50, lever_of(0.5));
        assert_eq!(0, lever_of(f32::NAN));
        assert_eq!(99, lever_of(3.0));
    }

    #[test]
    fn the_trigger_is_taken_on_player_ones_pad_only() {
        let config = PachinkoConfig::default();
        assert_eq!(vec![lever_trigger()], taken_controls(config, Some(0)));
        assert!(taken_controls(config, Some(1)).is_empty());
        let knob = PachinkoConfig { lever: LeverSource::Knob, ..config };
        assert!(taken_controls(knob, Some(0)).is_empty());
        let off = PachinkoConfig { off: true, ..config };
        assert!(taken_controls(off, Some(0)).is_empty());
    }
}
