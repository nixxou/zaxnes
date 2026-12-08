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
