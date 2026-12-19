//! LIBRETRO-PORTABLE L3: the Famicom expansion port's accessories of the games made for them,
//! as the application plugs them (`zax-app/src/application.rs`, `sample_zappers`), each read
//! from what the frontend gives a core: its `RetroPad`s, its keyboard, its pointer.
//!
//! | Accessory (game database) | Read from |
//! |---|---|
//! | Konami Hyper Shot (Hyper Olympic, Hyper Sports) | the B (Run) and A (Jump) of pads 1 and 2, taken off the pads, as the application's defaults |
//! | Pachinko controller | pad 1's R2, as deep as it is pressed |
//! | Party Tap | the keys 1 to 6, or pad 2's B, A, Y, X, L, R |
//! | Exciting Boxing | pad 1's L, Right, Left, R, Y, B, A, X (the application's layout) |
//! | Jissen Mahjong | the keys A to N, right Shift (Select), Enter (Start), 1 to 5 (the calls) |
//! | Oeka Kids tablet | the frontend's pointer (mouse or touch), its left button or touch the pen's |
//! | Microphone (every Famicom game) | pad 2's L3, or pad 1's L3 for a game without a coin slot |
//!
//! The Turbo File and the Battle Box keep their content in the save folder (`crate::ffi`).

use zax_gamedb::Expansion;
use zax_nes::input::{ButtonBox, Tablet};

use crate::core::Core;

/// `RETRO_DEVICE_ID_JOYPAD_*`.
pub mod pad {
    pub const B: u32 = 0;
    pub const Y: u32 = 1;
    pub const LEFT: u32 = 6;
    pub const RIGHT: u32 = 7;
    pub const A: u32 = 8;
    pub const X: u32 = 9;
    pub const L: u32 = 10;
    pub const R: u32 = 11;
    pub const R2: u32 = 13;
    pub const L3: u32 = 14;
}

/// `RETROK_*`: the keys read.
pub mod key {
    pub const RETURN: u32 = 13;
    pub const DIGIT_1: u32 = 49;
    pub const LETTER_A: u32 = 97;
    pub const RSHIFT: u32 = 303;
}

/// What the frontend reports this frame, as the accessories read it.
pub trait Reads {
    /// Whether button `id` of the `RetroPad` of `port` is held.
    fn pad(&self, port: u32, id: u32) -> bool;
    /// How deep button `id` of the `RetroPad` of `port` is pressed, 0 to 1 (1 for a digital
    /// button held, where the frontend gives no depth).
    fn depth(&self, port: u32, id: u32) -> f32;
    /// Whether key `id` (`RETROK_*`) is held.
    fn key(&self, id: u32) -> bool;
    /// Where the frontend's pointer is on the picture, 0 to 1 across and down; none away from
    /// it.
    fn pointer(&self) -> Option<(f32, f32)>;
    /// Whether the pointer's button is held (the mouse's left one, a touch).
    fn click(&self) -> bool;
}

/// The Konami Hyper Shot's four bits from the NES pads' word (pad 1 low byte, pad 2 high byte,
/// A in bit 0 and B in bit 1 of each): bit 0 player one's Run (B), bit 1 their Jump (A), bits
/// 2 and 3 player two's. The presses go off the pads, as in the application, so that the game
/// does not see them twice.
#[must_use]
pub fn runner_bits(word: &mut u16) -> u8 {
    let mut bits = 0;
    for (player, shift) in [(0_u8, 0_u16), (1, 8)] {
        let a = (*word >> shift) & 1 != 0;
        let b = (*word >> (shift + 1)) & 1 != 0;
        bits |= (u8::from(b) | (u8::from(a) << 1)) << (player * 2);
        *word &= !(0b11 << shift);
    }
    bits
}

/// The pachinko controller's lever for a pull of `pull` (0 to 1): 0 to
/// [`zax_nes::input::PACHINKO_LEVER_MAX`] (the application's `pachinko::lever_of`).
#[must_use]
pub fn lever_of(pull: f32) -> u8 {
    let pull = if pull.is_finite() { pull.clamp(0.0, 1.0) } else { 0.0 };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 99
    let lever = (pull * f32::from(zax_nes::input::PACHINKO_LEVER_MAX)).round() as u8;
    lever
}

/// The buttons held of `device`, bit `n` its button `n`.
#[must_use]
pub fn box_buttons(device: ButtonBox, reads: &dyn Reads) -> u32 {
    let held = |list: &mut dyn Iterator<Item = bool>| {
        list.enumerate()
            .filter(|(_, on)| *on)
            .fold(0_u32, |bits, (bit, _)| bits | (1 << bit))
    };
    match device {
        ButtonBox::PartyTap => {
            let quiz = [pad::B, pad::A, pad::Y, pad::X, pad::L, pad::R];
            held(&mut (0..6_u32).map(|n| reads.key(key::DIGIT_1 + n) || reads.pad(1, quiz[n as usize])))
        }
        ButtonBox::ExcitingBoxing => {
            let layout = [pad::L, pad::RIGHT, pad::LEFT, pad::R, pad::Y, pad::B, pad::A, pad::X];
            held(&mut layout.iter().map(|id| reads.pad(0, *id)))
        }
        ButtonBox::JissenMahjong => held(
            &mut (0..14_u32)
                .map(|n| reads.key(key::LETTER_A + n))
                .chain([reads.key(key::RSHIFT), reads.key(key::RETURN)])
                .chain((0..5_u32).map(|n| reads.key(key::DIGIT_1 + n))),
        ),
        ButtonBox::NetworkController => 0,
    }
}

/// Gives the accessory of the game in play what the player does this frame; `word` is the NES
/// pads' word, of which the Konami Hyper Shot takes its buttons.
pub fn feed(core: &mut Core, reads: &dyn Reads, word: &mut u16) {
    // The microphone of the Famicom's second pad: pad 2's L3, or pad 1's where the coins do
    // not take it.
    let heard = reads.pad(1, pad::L3) || (!core.has_coin_slot() && reads.pad(0, pad::L3));
    core.ports_mut().set_microphone(heard);
    let Some(expansion) = core.expansion_accessory() else {
        return;
    };
    match expansion {
        Expansion::KonamiHyperShot => {
            let bits = runner_bits(word);
            core.ports_mut().set_konami_hyper_shot(Some(bits));
        }
        Expansion::Pachinko => {
            let lever = lever_of(reads.depth(0, pad::R2));
            core.ports_mut().set_pachinko(Some(lever));
        }
        Expansion::PartyTap | Expansion::ExcitingBoxing | Expansion::JissenMahjong => {
            let device = match expansion {
                Expansion::PartyTap => ButtonBox::PartyTap,
                Expansion::ExcitingBoxing => ButtonBox::ExcitingBoxing,
                _ => ButtonBox::JissenMahjong,
            };
            let held = box_buttons(device, reads);
            core.ports_mut().set_button_box(Some((device, held)));
        }
        Expansion::OekaKids => {
            // MesenCE: the pen touches the tablet below its 48 top lines.
            let pixel = core.pixel_at(reads.pointer());
            let (x, y) = pixel.unwrap_or((-1, -1));
            core.ports_mut().set_tablet(Some(Tablet {
                x,
                y,
                touch: pixel.is_some() && y >= 48,
                click: reads.click(),
            }));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hyper_shot_takes_b_and_a_off_the_pads() {
        // Pad 1: A and Start; pad 2: B.
        let mut word = 0b0000_0001 | 0b0000_1000 | (0b10 << 8);
        assert_eq!(0b0110, runner_bits(&mut word));
        assert_eq!(0b0000_1000, word, "Start stays");
        assert_eq!(0, lever_of(0.0));
        assert_eq!(99, lever_of(1.0));
        assert_eq!(50, lever_of(0.5));
    }

    struct Keys(Vec<u32>, Vec<(u32, u32)>);
    impl Reads for Keys {
        fn pad(&self, port: u32, id: u32) -> bool {
            self.1.contains(&(port, id))
        }
        fn depth(&self, port: u32, id: u32) -> f32 {
            f32::from(u8::from(self.pad(port, id)))
        }
        fn key(&self, id: u32) -> bool {
            self.0.contains(&id)
        }
        fn pointer(&self) -> Option<(f32, f32)> {
            None
        }
        fn click(&self) -> bool {
            false
        }
    }

    #[test]
    fn the_boxes_read_their_keys_and_pads() {
        let party = Keys(vec![key::DIGIT_1 + 2], vec![(1, pad::R)]);
        assert_eq!(0b10_0100, box_buttons(ButtonBox::PartyTap, &party));
        let boxing = Keys(vec![], vec![(0, pad::L), (0, pad::X)]);
        assert_eq!(0b1000_0001, box_buttons(ButtonBox::ExcitingBoxing, &boxing));
        let mahjong = Keys(vec![key::LETTER_A + 13, key::RETURN, key::DIGIT_1 + 4], vec![]);
        assert_eq!((1 << 13) | (1 << 15) | (1 << 20), box_buttons(ButtonBox::JissenMahjong, &mahjong));
    }
}
