//! Lot FRAME-BLEND (owner request, 2026-12-15): `video.frame_blend`, the 2D picture of a game
//! that alternates two pictures every frame shown as the eye saw it on a CRT.
//!
//! Something Nerdy's MXM games (Former Dawn, Hover Boots) draw two versions of a sprite on
//! alternate frames, colours the NES has not got made by the eye from the two: their build tools
//! split each graphic into the two halves of its "ultimate colour palette" blend, and the game
//! only flips between them. A CRT lights each spot for a flash far brighter than an LCD holds it,
//! and the eye fuses the alternation; a panel shows each whole frame at a low level and the
//! alternation is seen as a flicker. `MesenMXM` ships its frame blender on (the average of the
//! last two frames) for that.
//!
//! The three choices:
//!
//! * Off: nothing runs.
//! * Auto (the default): every frame of the games on the boards that do it (MXM, mappers 800,
//!   801, 128.0 and 220.1), as `MesenMXM` does. Every other game is left as it is, without a byte
//!   kept: the board is asked once a frame. A first version mixed only while the alternation was
//!   seen (A, B, A, B on the colour indices), and the owner saw it flicker again whenever the
//!   hero walked: moving broke the pattern and the blend stopped (2026-12-15). On a still
//!   picture the mix changes nothing, so mixing always costs nothing in looks.
//! * Always: every game's last two frames mixed, as Mesen's option does (the sprites a game
//!   cycles when more than eight share a line are mixed too).
//!
//! The blend is an equal mix of the frame shown and the one before, in the colours the picture
//! is drawn in (the palette and the television look in force, the composite decoder's when it is
//! on). A Famicom 3D System picture is never mixed: its alternation is the two eyes.

use zax_engine3d::palette::{nes_color, nes_color_emphasized};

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

/// The colours of the last two emulated frames.
#[derive(Debug, Default)]
pub struct FrameBlend {
    /// The colours of the frame shown and of the one before, three bytes a pixel.
    current: Vec<u8>,
    previous: Vec<u8>,
    /// The palette mix ([`Self::apply_entries`]): the palette of the frame shown and of the one
    /// before, and the colours it builds the picture in.
    palettes: Option<([u8; 32], [u8; 32])>,
    scratch: Vec<u8>,
    /// The entries of the frame shown and of the one before.
    entries: Vec<u8>,
    previous_entries: Vec<u8>,
}

impl FrameBlend {
    /// Forgets the frames kept (a game changed, the blend was turned off).
    pub fn clear(&mut self) {
        if self.current.is_empty() && self.previous.is_empty() && self.palettes.is_none() {
            return;
        }
        *self = Self::default();
    }

    /// Whether frames are kept, that is whether the blend runs.
    #[must_use]
    pub fn blending(&self) -> bool {
        !self.current.is_empty() || self.palettes.is_some()
    }

    /// Mixes the 2D picture of this frame with the one before when it has to. `indices` and
    /// `emphasis` are the picture as the core made it; `rgb` is its colours when something
    /// already drew them (the composite decoder), empty otherwise, and receives the mixed
    /// colours. `new_frame` is whether an emulated frame was made since the last call (at 120 Hz
    /// the same frame is drawn twice). Nothing is kept with `mode` off, nor in Auto on a board
    /// that does not dither.
    pub fn apply(
        &mut self,
        mode: Mode,
        board_dithers: bool,
        new_frame: bool,
        (indices, emphasis): (&[u8], &[u8]),
        rgb: &mut Vec<u8>,
    ) {
        let mixing = match mode {
            Mode::Off => false,
            Mode::Auto => board_dithers,
            Mode::Always => true,
        };
        if !mixing || indices.is_empty() {
            self.clear();
            return;
        }
        if new_frame || self.current.len() != indices.len() * 3 {
            std::mem::swap(&mut self.current, &mut self.previous);
            colours_of(indices, emphasis, rgb, &mut self.current);
        }
        if self.previous.len() != self.current.len() {
            return;
        }
        rgb.clear();
        rgb.extend(
            self.current
                .iter()
                .zip(&self.previous)
                .map(|(&now, &before)| mix(now, before)),
        );
    }

    /// The palette mix (owner request, 2026-12-15): a **sprite** pixel mixed with the colour its
    /// palette entry had the frame before, and every other pixel with the same pixel the frame
    /// before. Former Dawn's sprites keep their sub-palette and alternate the palette RAM
    /// (measured: no sprite pattern alternates, the palette is written in the vertical blank
    /// only), so a sprite gets its "ultimate colour palette" colour in its own frame, with no
    /// trail behind it when it moves. Its background alternates the sub-palette of its tiles
    /// instead (the board's attributes: a pixel drawn with entry `$0D` one frame, `$05` the
    /// next, owner's savestate of the manor), so the partner of a background pixel is the pixel
    /// itself the frame before, as in [`Self::apply`]; the background moves little.
    /// `entries` is the entry of each pixel (`0xFF` where none, [`zax_nes::NesCore::pixel_entries`])
    /// and `palette` and `before` the palettes of the frame and of the one before it, kept by
    /// the core so that they are always two consecutive frames; a sprite pixel is mixed by its
    /// entry only where its colour is still its entry's (the overscan or a margin may have
    /// replaced it). Same arguments as [`Self::apply`].
    pub fn apply_entries(
        &mut self,
        new_frame: bool,
        (indices, emphasis): (&[u8], &[u8]),
        (entries, [palette, before]): (&[u8], [[u8; 32]; 2]),
        rgb: &mut Vec<u8>,
    ) {
        self.palettes = Some((palette, before));
        if indices.is_empty() || entries.len() != indices.len() {
            self.current.clear();
            self.previous.clear();
            return;
        }
        if new_frame || self.current.len() != indices.len() * 3 {
            std::mem::swap(&mut self.current, &mut self.previous);
            colours_of(indices, emphasis, rgb, &mut self.current);
            std::mem::swap(&mut self.entries, &mut self.previous_entries);
            self.entries.clear();
            self.entries.extend_from_slice(entries);
        }
        let mut colours = std::mem::take(&mut self.scratch);
        colours.clear();
        colours.extend_from_slice(&self.current);
        let frames = self.previous.len() == self.current.len();
        let with_emphasis = emphasis.len() == indices.len();
        // A sprite pixel drawn with another entry the frame before at the same place (some
        // sprites alternate their sub-palette too, the owner's movie) is mixed with that pixel.
        let previous_entries =
            (self.previous_entries.len() == entries.len()).then_some(&self.previous_entries[..]);
        for (at, (&index, &entry)) in indices.iter().zip(entries).enumerate() {
            let by_entry = (0x10..0x20).contains(&entry)
                && palette[usize::from(entry)] & 0x3F == index & 0x3F
                && previous_entries.is_none_or(|before| before[at] == entry);
            if !by_entry {
                if frames {
                    let pixel = &mut colours[at * 3..at * 3 + 3];
                    let before = &self.previous[at * 3..at * 3 + 3];
                    for (channel, &old) in pixel.iter_mut().zip(before) {
                        *channel = mix(*channel, old);
                    }
                }
                continue;
            }
            let old = before[usize::from(entry)];
            if old & 0x3F == index & 0x3F {
                continue;
            }
            let old = usize::from(old & 0x3F);
            let partner = match emphasis.get(at) {
                Some(&bits) if with_emphasis && bits != 0 => nes_color_emphasized(old, bits),
                _ => nes_color(old),
            };
            let pixel = &mut colours[at * 3..at * 3 + 3];
            pixel[0] = mix(pixel[0], partner.r);
            pixel[1] = mix(pixel[1], partner.g);
            pixel[2] = mix(pixel[2], partner.b);
        }
        rgb.clear();
        rgb.extend_from_slice(&colours);
        self.scratch = colours;
    }
}

/// The equal mix of two channels, rounded up.
fn mix(a: u8, b: u8) -> u8 {
    u8::try_from((u16::from(a) + u16::from(b)).div_ceil(2)).unwrap_or(0xFF)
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

    fn mixed(a: u8, b: u8) -> u8 {
        u8::try_from((u16::from(a) + u16::from(b)).div_ceil(2)).unwrap()
    }

    #[test]
    fn off_and_other_boards_keep_nothing() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        for (mode, board) in [(Mode::Off, true), (Mode::Off, false), (Mode::Auto, false)] {
            for turn in 0..8 {
                let picture = frame(256, 0x0F, if turn % 2 == 0 { 0x07 } else { 0x06 }, 64);
                blend.apply(mode, board, true, (&picture, &[]), &mut rgb);
                assert!(rgb.is_empty() && !blend.blending());
            }
        }
    }

    #[test]
    fn auto_mixes_every_frame_of_a_dithering_board() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        for turn in 0..6 {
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
            if turn == 0 {
                // Nothing before the first frame to mix it with.
                assert!(rgb.is_empty());
            }
        }
        let (one, two) = (nes_color(0x16), nes_color(0x2A));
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
        rgb.clear();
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
    fn the_palette_mix_mixes_an_entry_with_its_colour_the_frame_before() {
        let mut blend = FrameBlend::default();
        let mut rgb = Vec::new();
        // Pixel 0 drawn with entry 0x11, which alternates 0x07 / 0x0F; pixel 1 with entry 0x01,
        // which stays 0x30; pixel 2 without an entry; pixel 3 tagged 0x11 but replaced by the
        // overscan (its colour is not its entry's).
        let entries = [0x11, 0x01, 0xFF, 0x11];
        let mut palette = [0u8; 32];
        palette[0x01] = 0x30;
        let mut before = palette;
        for turn in 0..4 {
            before = palette;
            palette[0x11] = if turn % 2 == 0 { 0x07 } else { 0x0F };
            let picture = [palette[0x11], 0x30, 0x21, 0x0D];
            rgb.clear();
            blend.apply_entries(
                true,
                (&picture, &[]),
                (&entries, [palette, before]),
                &mut rgb,
            );
        }
        let (one, two) = (nes_color(0x07), nes_color(0x0F));
        assert_eq!(
            &rgb[..3],
            &[
                mixed(one.r, two.r),
                mixed(one.g, two.g),
                mixed(one.b, two.b)
            ]
        );
        let steady = nes_color(0x30);
        assert_eq!(&rgb[3..6], &[steady.r, steady.g, steady.b]);
        let plain = nes_color(0x21);
        assert_eq!(&rgb[6..9], &[plain.r, plain.g, plain.b]);
        let replaced = nes_color(0x0D);
        assert_eq!(&rgb[9..12], &[replaced.r, replaced.g, replaced.b]);
        // A frame drawn twice keeps the same mix.
        let first = rgb.clone();
        rgb.clear();
        let picture = [palette[0x11], 0x30, 0x21, 0x0D];
        blend.apply_entries(
            false,
            (&picture, &[]),
            (&entries, [palette, before]),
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
