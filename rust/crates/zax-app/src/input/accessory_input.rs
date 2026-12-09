//! What the player does with the accessory of the game in play, read once a displayed frame
//! and given to the core: the Arkanoid paddle, the Super NES mouse, a mat. Each is set as a
//! Zapper is ([`ZapperSlot`]): what aims a Zapper turns the paddle's knob or moves the mouse,
//! and the triggers are the buttons.

use zax_nes::input::{Accessory, InputPorts};

use super::input_bindings::InputBindings;
use super::zapper_aim::{AimFrame, AimTarget, ZapperAimer};
use super::zapper_config::ZapperSlot;

/// The port whose sight the paddle uses in the aimer: port 2's, which holds no Zapper while
/// it holds the paddle.
const PADDLE_PORT: usize = 1;

/// Reads the accessory `accessory` as the bindings set it and gives it to `ports`.
pub fn drive(
    accessory: Accessory,
    bindings: &InputBindings,
    aimer: &mut ZapperAimer,
    frame: &AimFrame<'_>,
    ports: &mut InputPorts,
) {
    ports.set_accessory(accessory);
    if !matches!(accessory, Accessory::SnesMouse) {
        aimer.release_mouse();
    }
    match accessory {
        Accessory::None => {}
        Accessory::VausNes | Accessory::VausFamicom => {
            let config = bindings.zapper(ZapperSlot::Paddle);
            let calibration = bindings.gun_calibration(config.calibration_key());
            let aim = aimer.sample(PADDLE_PORT, config, calibration, frame);
            ports.set_paddle(knob(aim.target, frame.size), aim.trigger);
        }
        Accessory::SnesMouse => {
            let (dx, dy, buttons) = aimer.mouse_motion(bindings.zapper(ZapperSlot::Mouse), frame);
            ports.move_mouse(dx, dy, buttons);
        }
        Accessory::PowerPad { .. } | Accessory::FamilyTrainer { .. } => {
            ports.set_mat(aimer.mat_buttons(bindings.zapper(ZapperSlot::Mat), frame));
        }
    }
}

/// How far the pachinko controller's lever is pulled, 0 to 1, as `bindings` set it: player one's
/// right trigger (the paddle's button pulls it all the way), or the paddle's knob. A pad whose
/// Hotkey is held pulls nothing (its trigger is then a combination's).
pub fn pachinko_pull(bindings: &InputBindings, aimer: &mut ZapperAimer, frame: &AimFrame<'_>) -> f32 {
    use super::pachinko::{lever_trigger, LeverSource};
    let config = bindings.zapper(ZapperSlot::Paddle);
    let calibration = bindings.gun_calibration(config.calibration_key());
    let aim = aimer.sample(PADDLE_PORT, config, calibration, frame);
    match bindings.pachinko().lever {
        LeverSource::Knob => knob(aim.target, frame.size),
        LeverSource::Trigger => {
            let pad = frame.player_pads[0].and_then(|identity| {
                frame
                    .hub
                    .devices()
                    .into_iter()
                    .find(|pad| pad.identity().eq_ignore_ascii_case(identity))
            });
            let depth = pad.map_or(0.0, |pad| {
                let hotkey = frame.hotkey_held
                    || frame
                        .hotkey
                        .is_some_and(|hotkey| pad.is_standard() && pad.value(hotkey) > 0.5);
                if hotkey {
                    0.0
                } else {
                    pad.value(lever_trigger())
                }
            });
            if aim.trigger {
                1.0
            } else {
                depth
            }
        }
    }
}

/// The Konami Hyper Shot's four bits for the core, from what the player bound (`held`, by
/// [`super::zapper_config::RunnerButton`]): a button bound to nothing is the B or A of its
/// player in `snapshot`, which is taken off that player's pad so that the game does not see the
/// press twice.
pub fn runner_word(held: [Option<bool>; 4], snapshot: &mut super::InputSnapshot) -> u8 {
    use super::zapper_config::RunnerButton;
    let words = [snapshot.player_one, snapshot.player_two];
    let mut taken = [super::InputAction::NONE; 2];
    let mut buttons = 0;
    for button in RunnerButton::ALL {
        let pressed = held[button.index()].unwrap_or_else(|| {
            let (player, action) = button.default_button();
            taken[player] |= action;
            words[player].contains(action)
        });
        if pressed {
            buttons |= 1 << button.index();
        }
    }
    snapshot.player_one = super::InputAction::from_bits(snapshot.player_one.bits() & !taken[0].bits());
    snapshot.player_two = super::InputAction::from_bits(snapshot.player_two.bits() & !taken[1].bits());
    buttons
}

/// Where the paddle's knob is, 0 to 1, for an aim at `target` in a render target of `size`:
/// how far across the aim is.
#[must_use]
pub fn knob(target: AimTarget, size: [f32; 2]) -> f32 {
    match target {
        AimTarget::Pointer([x, _]) => (x / size[0].max(1.0)).clamp(0.0, 1.0),
        #[allow(clippy::cast_precision_loss)] // 0 to 255
        AimTarget::Pixel(position) => (position.x as f32 / 255.0).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{InputAction, InputSnapshot};

    #[test]
    fn the_hyper_shot_buttons_bound_to_nothing_are_the_players_b_and_a_and_leave_the_pad() {
        let mut snapshot = InputSnapshot::EMPTY;
        snapshot.player_one = InputAction::B | InputAction::START;
        snapshot.player_two = InputAction::A;
        assert_eq!(0b1001, runner_word([None; 4], &mut snapshot));
        assert_eq!(InputAction::START, snapshot.player_one);
        assert!(snapshot.player_two.is_empty());
        // Player 1's Jump bound elsewhere and held: player 1's A stays on the pad.
        let mut snapshot = InputSnapshot::EMPTY;
        snapshot.player_one = InputAction::A;
        assert_eq!(0b0010, runner_word([None, Some(true), None, None], &mut snapshot));
        assert_eq!(InputAction::A, snapshot.player_one);
    }
}
