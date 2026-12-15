//! Lot FRAME-BLEND (owner request, 2026-12-15): `video.frame_blend`, the 2D picture of a game
//! that alternates two pictures every frame shown as the eye saw it on a CRT.
//!
//! Something Nerdy's MXM games (Former Dawn, Hover Boots) draw two versions of a sprite on
//! alternate frames, colours the NES has not got made by the eye from the two. A CRT lights each
//! spot for a flash a thousand times brighter than an LCD holds it, and the eye fuses the
//! alternation; a panel shows each whole frame at a low level and the alternation is seen as a
//! flicker. `MesenMXM` ships its frame blender on (the average of the last two frames) for that.
//!
//! The three choices:
//!
//! * Off: nothing runs.
//! * Auto (the default): only on the boards whose games do it (MXM, mappers 800, 801, 128.0 and
//!   220.1), and only while the alternation is seen. Every other game is left as it is, without
//!   a byte compared: the board is asked once a frame, the frames are not kept.
//! * Always: every game's last two frames mixed, as Mesen's option does (the sprites a game
//!   cycles when more than eight share a line are mixed too).
//!
//! The alternation is read on the colour indices, so exactly: a pixel whose index goes A, B, A,
//! B over the last four emulated frames is dithered. Enough of them for two frames in a row and
//! the blend starts; it holds for half a second after the last one seen, so that a scene where
//! the dithered sprite leaves the screen for a moment does not switch it off and on.
//!
//! The blend is an equal mix of the frame shown and the one before, in the colours the picture
//! is drawn in (the palette and the television look in force, the composite decoder's when it is
//! on). A Famicom 3D System picture is never mixed: its alternation is the two eyes.

use zax_engine3d::palette::{nes_color, nes_color_emphasized};

/// The pixels that have to alternate in a frame for it to count as dithered.
const DITHERED_PIXELS: usize = 32;
/// The dithered frames in a row that start the blend.
const FRAMES_TO_START: u32 = 2;
/// The frames the blend holds after the last dithered one (half a second at 60 frames).
const HOLD_FRAMES: u32 = 30;

/// `video.frame_blend`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Auto,
    Always,
}

impl Mode {
    /// The mode of the setting's value (0 off, 1 auto, 2 always).
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            0 => Self::Off,
            2 => Self::Always,
            _ => Self::Auto,
        }
    }
}

/// Whether the board numbered `mapper` (submapper `submapper`) is one whose games alternate two
/// pictures: Something Nerdy's MXM boards.
#[must_use]
pub const fn board_dithers(mapper: i32, submapper: i32) -> bool {
    matches!((mapper, submapper), (800 | 801, _) | (128, 0) | (220, 1))
}

/// The frames kept and the state of the detection.
#[derive(Debug, Default)]
pub struct FrameBlend {
    /// The colour indices of the last three emulated frames, the newest first.
    history: [Vec<u8>; 3],
    /// The colours of the frame shown and of the one before, three bytes a pixel.
    current: Vec<u8>,
    previous: Vec<u8>,
    /// The dithered frames in a row.
    seen: u32,
    /// The frames the blend still holds.
    hold: u32,
}

impl FrameBlend {
    /// Forgets the frames kept (a game changed, the blend was turned off).
    pub fn clear(&mut self) {
        if self.current.is_empty() && self.history[0].is_empty() {
            return;
        }
        *self = Self::default();
    }

    /// Whether the blend is mixing the frames now (for the tests and the log).
    #[must_use]
    pub const fn blending(&self) -> bool {
        self.hold > 0
    }

    /// Mixes the 2D picture of this frame with the one before when it has to. `indices` and
    /// `emphasis` are the picture as the core made it; `rgb` is its colours when something
    /// already drew them (the composite decoder), empty otherwise, and receives the mixed
    /// colours. `new_frame` is whether an emulated frame was made since the last call (at 120 Hz
    /// the same frame is drawn twice). Nothing is kept or compared with `mode` off, nor in Auto
    /// on a board that does not dither.
    pub fn apply(
        &mut self,
        mode: Mode,
        board_dithers: bool,
        new_frame: bool,
        (indices, emphasis): (&[u8], &[u8]),
        rgb: &mut Vec<u8>,
    ) {
        let watched = match mode {
            Mode::Off => false,
            Mode::Auto => board_dithers,
            Mode::Always => true,
        };
        if !watched || indices.is_empty() {
            self.clear();
            return;
        }
        if new_frame || self.current.len() != indices.len() * 3 {
            if mode == Mode::Auto {
                self.detect(indices);
            }
            std::mem::swap(&mut self.current, &mut self.previous);
            colours_of(indices, emphasis, rgb, &mut self.current);
        }
        let mixing = mode == Mode::Always || self.hold > 0;
        if !mixing || self.previous.len() != self.current.len() {
            return;
        }
        rgb.clear();
        rgb.extend(
            self.current
                .iter()
                .zip(&self.previous)
                .map(|(&now, &before)| {
                    u8::try_from((u16::from(now) + u16::from(before)).div_ceil(2)).unwrap_or(0xFF)
                }),
        );
    }

    /// Counts the pixels of `indices` that alternate with the three frames before, and moves the
    /// blend on or off.
    fn detect(&mut self, indices: &[u8]) {
        let [newer, middle, older] = &self.history;
        let dithered = if newer.len() == indices.len()
            && middle.len() == indices.len()
            && older.len() == indices.len()
        {
            indices
                .iter()
                .zip(newer)
                .zip(middle.iter().zip(older))
                .filter(|((&now, &one), (&two, &three))| {
                    let (now, one, two, three) = (now & 0x3F, one & 0x3F, two & 0x3F, three & 0x3F);
                    now == two && one == three && now != one
                })
                .take(DITHERED_PIXELS)
                .count()
        } else {
            0
        };
        if dithered >= DITHERED_PIXELS {
            self.seen = self.seen.saturating_add(1);
            if self.seen >= FRAMES_TO_START {
                self.hold = HOLD_FRAMES;
            }
        } else {
            self.seen = 0;
            self.hold = self.hold.saturating_sub(1);
        }
        self.history.rotate_right(1);
        self.history[0].clear();
        self.history[0].extend_from_slice(indices);
    }
}

/// The colours of the picture into `out`: `rgb` when it has them, else the indices in the
/// palette in force with their emphasis.
fn colours_of(indices: &[u8], emphasis: &[u8], rgb: &[u8], out: &mut Vec<u8>) {
    out.clear();
    if rgb.len() == indices.len() * 3 {
        out.extend_from_slice(rgb);
        return;
    }
    let with_emphasis = emphasis.len() == indices.len();
    out.reserve(indices.len() * 3);
    for (at, &index) in indices.iter().enumerate() {
        let index = usize::from(index & 0x3F);
        let colour = match emphasis.get(at) {
            Some(&bits) if with_emphasis && bits != 0 => nes_color_emphasized(index, bits),
            _ => nes_color(index),
        };
        out.extend_from_slice(&[colour.r, colour.g, colour.b]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of `n` pixels of index `a`, its first `dithered` pixels of index `b`.
    fn frame(n: usize, a: u8, b: u8, dithered: usize) -> Vec<u8> {
        (0..n).map(|at| if at < dithered { b } else { a }).collect()
    }

    #[test]
    fn off_and_other_boards_keep_nothing() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        for mode in [Mode::Off, Mode::Auto] {
            for turn in 0..8 {
                let picture = frame(256, 0x0F, if turn % 2 == 0 { 0x07 } else { 0x06 }, 64);
                blend.apply(mode, false, true, (&picture, &[]), &mut rgb);
                assert!(rgb.is_empty());
                assert!(blend.history[0].is_empty() && blend.current.is_empty());
            }
        }
    }

    #[test]
    fn auto_mixes_an_alternation_and_lets_a_still_picture_be() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        // A still picture: never mixed.
        for _ in 0..10 {
            blend.apply(
                Mode::Auto,
                true,
                true,
                (&frame(256, 0x21, 0x21, 0), &[]),
                &mut rgb,
            );
            assert!(rgb.is_empty() && !blend.blending());
        }
        // Two colours alternating on 64 pixels: mixed from the fifth frame (three before to
        // compare with, then two dithered frames in a row).
        let mut started = None;
        for turn in 0..12 {
            let b = if turn % 2 == 0 { 0x16 } else { 0x2A };
            // The application clears its colours every frame (the composite decoder's step).
            rgb.clear();
            blend.apply(
                Mode::Auto,
                true,
                true,
                (&frame(256, 0x21, b, 64), &[]),
                &mut rgb,
            );
            if blend.blending() && started.is_none() {
                started = Some(turn);
            }
        }
        assert_eq!(started, Some(4));
        let (one, two) = (nes_color(0x16), nes_color(0x2A));
        let mixed = |a: u8, b: u8| u8::try_from((u16::from(a) + u16::from(b)).div_ceil(2)).unwrap();
        assert_eq!(
            &rgb[..3],
            &[
                mixed(one.r, two.r),
                mixed(one.g, two.g),
                mixed(one.b, two.b)
            ]
        );
        // The still part keeps its colour.
        let still = nes_color(0x21);
        assert_eq!(&rgb[255 * 3..], &[still.r, still.g, still.b]);
        // The alternation stops: the blend holds half a second, then stops.
        for _ in 0..HOLD_FRAMES + 2 {
            rgb.clear();
            blend.apply(
                Mode::Auto,
                true,
                true,
                (&frame(256, 0x21, 0x21, 0), &[]),
                &mut rgb,
            );
        }
        assert!(!blend.blending());
    }

    #[test]
    fn a_frame_drawn_twice_is_mixed_with_the_same_one_before() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        blend.apply(
            Mode::Always,
            false,
            true,
            (&frame(4, 0x30, 0x30, 0), &[]),
            &mut rgb,
        );
        blend.apply(
            Mode::Always,
            false,
            true,
            (&frame(4, 0x0F, 0x0F, 0), &[]),
            &mut rgb,
        );
        let first = rgb.clone();
        rgb.clear();
        blend.apply(
            Mode::Always,
            false,
            false,
            (&frame(4, 0x0F, 0x0F, 0), &[]),
            &mut rgb,
        );
        assert_eq!(rgb, first);
    }

    #[test]
    fn the_boards_that_dither() {
        assert!(board_dithers(800, 0) && board_dithers(801, 3));
        assert!(board_dithers(128, 0) && board_dithers(220, 1));
        assert!(!board_dithers(128, 1) && !board_dithers(220, 0) && !board_dithers(4, 0));
    }
}
