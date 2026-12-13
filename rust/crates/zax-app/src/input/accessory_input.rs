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
    // Subor's mouse (lot KEYBOARDS) keeps the pointer's place as the Super NES mouse does.
    let subor_mouse = ports.subor_mouse_plugged() || ports.ps2_mouse_plugged();
    if !matches!(accessory, Accessory::SnesMouse) && !subor_mouse {
        aimer.release_mouse();
    }
    match accessory {
        Accessory::None => {}
        Accessory::VausNes | Accessory::VausFamicom => {
            let (knob, button) = paddle_knob(bindings, aimer, frame);
            ports.set_paddle(knob, button);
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

/// The paddle's knob (0 to 1) and its button, as `bindings` set them ([`super::paddle`]):
/// player one's L2 and R2 (the deeper the faster), an axis of a chosen pad or joystick, or a
/// chosen `RawInput` mouse. The button is what the player bound in the paddle's tab, else A of
/// player one's pad (and the chosen mouse's left button). A pad whose Hotkey is held turns
/// nothing (its triggers are then a combination's).
pub fn paddle_knob(
    bindings: &InputBindings,
    aimer: &mut ZapperAimer,
    frame: &AimFrame<'_>,
) -> (f32, bool) {
    use super::paddle::{knob_button, knob_of_axis, knob_triggers, moved, turned, KnobSource};
    use super::zapper_config::{axis_value, AimMode};
    let paddle = bindings.paddle();
    // The button: the bindings of the paddle's tab, read as the pointer's family (the tab has
    // no aim mode).
    let mut config = bindings.zapper(ZapperSlot::Paddle).clone();
    config.mode = AimMode::System;
    let chosen = config.has_chosen_actions(config.mode.family());
    let bound = chosen && aimer.sample(PADDLE_PORT, &config, None, frame).trigger;
    let pad = player_one_pad(frame).filter(|pad| !hotkey_held(*pad, frame));
    let pad_button = !chosen && pad.is_some_and(|pad| pad.value(knob_button()) > 0.5);
    let before = aimer.paddle_knob.unwrap_or(0.5);
    let (knob, mouse_button) = match paddle.source {
        KnobSource::Triggers => {
            let [left, right] =
                knob_triggers().map(|control| pad.map_or(0.0, |pad| pad.value(control)));
            (
                turned(before, left, right, paddle.speed, frame.seconds),
                false,
            )
        }
        KnobSource::Axis => {
            let device = if paddle.axis_device.is_empty() {
                player_one_pad(frame)
            } else {
                frame
                    .hub
                    .devices()
                    .iter()
                    .find(|pad| pad.identity().eq_ignore_ascii_case(&paddle.axis_device))
                    .map(AsRef::as_ref)
            };
            let knob = device.map_or(before, |device| {
                knob_of_axis(axis_value(device, paddle.axis), paddle.invert)
            });
            (knob, false)
        }
        KnobSource::Raw => {
            let mut mouse = super::zapper_config::ZapperConfig::default();
            mouse.mode = AimMode::Raw;
            mouse.raw_device.clone_from(&paddle.raw_device);
            mouse.speed = 1.0;
            let (dx, _, buttons) = aimer.mouse_motion(&mouse, frame);
            (
                moved(before, dx, paddle.raw_speed),
                !chosen && buttons & 1 != 0,
            )
        }
    };
    aimer.paddle_knob = Some(knob);
    (knob, bound || pad_button || mouse_button)
}

/// The pad of player one, if one plays it.
fn player_one_pad<'a>(frame: &AimFrame<'a>) -> Option<&'a dyn zax_platform::input::GamepadDevice> {
    frame.player_pads[0].and_then(|identity| {
        frame
            .hub
            .devices()
            .iter()
            .find(|pad| pad.identity().eq_ignore_ascii_case(identity))
            .map(AsRef::as_ref)
    })
}

/// Whether the Hotkey is held for `pad`.
fn hotkey_held(pad: &dyn zax_platform::input::GamepadDevice, frame: &AimFrame<'_>) -> bool {
    frame.hotkey_held
        || frame
            .hotkey
            .is_some_and(|hotkey| pad.is_standard() && pad.value(hotkey) > 0.5)
}

/// How far the pachinko controller's lever is pulled, 0 to 1, as `bindings` set it: player one's
/// right trigger (the paddle's button pulls it all the way), or the paddle's knob. A pad whose
/// Hotkey is held pulls nothing (its trigger is then a combination's).
pub fn pachinko_pull(
    bindings: &InputBindings,
    aimer: &mut ZapperAimer,
    frame: &AimFrame<'_>,
) -> f32 {
    use super::pachinko::{lever_trigger, LeverSource};
    match bindings.pachinko().lever {
        LeverSource::Knob => paddle_knob(bindings, aimer, frame).0,
        LeverSource::Trigger => {
            let config = bindings.zapper(ZapperSlot::Paddle);
            let calibration = bindings.gun_calibration(config.calibration_key());
            let aim = aimer.sample(PADDLE_PORT, config, calibration, frame);
            let depth = player_one_pad(frame)
                .filter(|pad| !hotkey_held(*pad, frame))
                .map_or(0.0, |pad| pad.value(lever_trigger()));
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
    snapshot.player_one =
        super::InputAction::from_bits(snapshot.player_one.bits() & !taken[0].bits());
    snapshot.player_two =
        super::InputAction::from_bits(snapshot.player_two.bits() & !taken[1].bits());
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
        assert_eq!(
            0b0010,
            runner_word([None, Some(true), None, None], &mut snapshot)
        );
        assert_eq!(InputAction::A, snapshot.player_one);
    }
}

/// Lot FNS-MODEM: the Famicom Network Controller's keypad from the computer's keyboard (bit 0
/// the `0` key ... bit 9 `9`, then `*`, `#`, `.`, `C`, bit 15 通信終了): the digits of the row
/// or of the numeric keypad, `*` the keypad's `*`, `#` its `/`, `.` the full stop or the
/// keypad's, `C` Backspace, 通信終了 (end of communication) End.
#[must_use]
pub fn fns_keypad_word(keyboard: &dyn zax_platform::input::KeyboardDevice) -> u16 {
    use zax_platform::input::Key;
    let down = |keys: &[Key]| keys.iter().any(|key| keyboard.is_down(*key as i32));
    let digits = [
        [Key::Number0, Key::Keypad0],
        [Key::Number1, Key::Keypad1],
        [Key::Number2, Key::Keypad2],
        [Key::Number3, Key::Keypad3],
        [Key::Number4, Key::Keypad4],
        [Key::Number5, Key::Keypad5],
        [Key::Number6, Key::Keypad6],
        [Key::Number7, Key::Keypad7],
        [Key::Number8, Key::Keypad8],
        [Key::Number9, Key::Keypad9],
    ];
    let others: [(&[Key], u16); 5] = [
        (&[Key::KeypadMultiply], 10),
        (&[Key::KeypadDivide], 11),
        (&[Key::Period, Key::KeypadDecimal], 12),
        (&[Key::Backspace], 13),
        (&[Key::End], 15),
    ];
    let mut word = 0;
    for (bit, keys) in (0..).zip(digits) {
        if down(&keys) {
            word |= 1 << bit;
        }
    }
    for (keys, bit) in others {
        if down(keys) {
            word |= 1 << bit;
        }
    }
    word
}
