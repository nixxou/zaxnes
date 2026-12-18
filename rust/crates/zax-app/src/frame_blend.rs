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
//! The modes (owner, 2026-12-18: `video.frame_blend` is now an on/off for every game, and the
//! boards' own fix `emu.mxm_flicker_fix`, in the Emulation tab, chooses between the palette mix
//! and the frame blend, which is Auto):
//!
//! * Off: nothing runs.
//! * Auto: every frame of the games on the boards that do it (MXM, mappers 800,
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

/// What the frames are mixed for: `video.frame_blend` (every game) and the frame blend of
/// `emu.mxm_flicker_fix` (the boards that alternate halves).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Auto,
    Always,
}

impl Mode {
    /// The mode of `video.frame_blend` (`every_game`) and of the flicker fix: every game's
    /// frames, else the boards' when the fix blends (the palette mix blends the boards that tell
    /// no phase, the caller leaving out those it watches), else none.
    #[must_use]
    pub const fn of(every_game: bool, fix: FlickerFix) -> Self {
        match (every_game, fix) {
            (true, _) => Self::Always,
            (false, FlickerFix::Off) => Self::Off,
            (false, FlickerFix::PaletteMix | FlickerFix::FrameBlend) => Self::Auto,
        }
    }
}

/// `emu.mxm_flicker_fix` (owner, 2026-12-18): the fix of the flicker of the boards whose games
/// alternate two halves of their picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlickerFix {
    Off,
    /// The halves mixed by palette entry on the boards that tell their phase (800, 801), the
    /// frames on the others.
    PaletteMix,
    /// The last two frames mixed.
    FrameBlend,
}

impl FlickerFix {
    /// The fix of the setting's value (0 off, 1 palette mix, 2 frame blend).
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            0 => Self::Off,
            2 => Self::FrameBlend,
            _ => Self::PaletteMix,
        }
    }
}

/// Whether the board numbered `mapper` (submapper `submapper`) is one whose games alternate two
/// pictures: Something Nerdy's MXM boards.
#[must_use]
pub const fn board_dithers(mapper: i32, submapper: i32) -> bool {
    matches!((mapper, submapper), (800 | 801, _) | (128, 0) | (220, 1))
}

/// Whether the board numbered `mapper` tells which half of its picture a game drew
/// ([`zax_nes::cartridges::Cartridge::display_phase`], `$5081` on MXM-1): the boards the palette
/// mix (`emu.mxm_flicker_fix`) watches.
#[must_use]
pub const fn board_phases(mapper: i32) -> bool {
    matches!(mapper, 800 | 801)
}

/// The frames the board's phase must flip in a row before the palette mix starts (owner,
/// 2026-12-16).
pub const DITHER_CONFIRM: u8 = 8;
/// The frames without a flip after which it stops: the frames the game lags do not stop it
/// (owner's log, 2026-12-16: Former Dawn holds one half 4 frames at a time while walking, the
/// mix went off and on again). As long as the core's partner frame may be (`PARTNER_AGE`).
pub const DITHER_RELEASE: u8 = 8;

/// Lot FRAME-BLEND: whether the game alternates its two halves now, from the board's phase
/// (`$5081` bit 1 on MXM-1, [`zax_nes::cartridges::Cartridge::display_phase`]). A board with no
/// phase never starts the mix, nor a game that writes the register without flipping it every
/// frame. Watched once per displayed frame on the real frame (the run-ahead's frame is put back
/// before), `emulated` the frames emulated since the last look: an even count expects the same
/// half.
#[derive(Debug, Default, Clone, Copy)]
pub struct DitherWatch {
    last: Option<bool>,
    flips: u8,
    holds: u8,
    active: bool,
    /// The last looks (phase, frames emulated), oldest first, for the log line of a change.
    history: [(Option<bool>, u32); 12],
}

impl DitherWatch {
    /// Takes the phase of the last emulated frame; returns whether the mix just started
    /// (`Some(true)`) or stopped (`Some(false)`).
    pub fn update(&mut self, phase: Option<bool>, emulated: u32) -> Option<bool> {
        if emulated == 0 {
            return None;
        }
        self.history.rotate_left(1);
        self.history[11] = (phase, emulated);
        let flipped = match (self.last, phase) {
            (Some(was), Some(now)) => (was != now) == (emulated % 2 == 1),
            _ => false,
        };
        self.last = phase;
        if flipped {
            self.flips = self.flips.saturating_add(1);
            self.holds = 0;
        } else {
            self.holds = self.holds.saturating_add(1);
            self.flips = 0;
        }
        let was = self.active;
        if phase.is_none() || self.holds >= DITHER_RELEASE {
            self.active = false;
        } else if self.flips >= DITHER_CONFIRM {
            self.active = true;
        }
        (was != self.active).then_some(self.active)
    }

    /// Whether the mix runs.
    #[must_use]
    pub const fn active(&self) -> bool {
        self.active
    }

    /// The last looks as text, for the log: `1` and `0` the phase (`-` none), `xN` when N
    /// frames were emulated at once.
    #[must_use]
    pub fn history_text(&self) -> String {
        self.history
            .iter()
            .map(|(phase, emulated)| {
                let half = match phase {
                    Some(true) => "1",
                    Some(false) => "0",
                    None => "-",
                };
                if *emulated > 1 {
                    format!("{half}x{emulated}")
                } else {
                    half.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Forgets the game watched (another game, the mix not asked for); returns whether the mix
    /// was running.
    pub fn reset(&mut self) -> bool {
        let was = self.active;
        *self = Self::default();
        was
    }
}

/// Lot FRAME-BLEND: the palette mix of the sprites the smooth scrolling draws apart
/// (`SceneState::picture_overlay`, colour indices, `HIDDEN_PIXEL` where none): `rgba` receives
/// them mixed with their partners in the core's other half, four bytes a pixel, ready for the
/// renderer's direct-colour overlay. Empty when the overlay and the core's frame differ in size.
pub fn mix_overlay(overlay: &[u8], frames: &EntryFrames<'_>, rgba: &mut Vec<u8>) {
    rgba.clear();
    if overlay.is_empty() || frames.partner_pixels.len() != overlay.len() {
        return;
    }
    rgba.reserve(overlay.len() * 4);
    for (&index, &partner) in overlay.iter().zip(frames.partner_pixels) {
        if index == zax_render::interop::HIDDEN_PIXEL {
            rgba.extend_from_slice(&[0; 4]);
            continue;
        }
        let own = nes_color(usize::from(index & 0x3F));
        if partner == 0xFF || partner & 0x3F == index & 0x3F {
            rgba.extend_from_slice(&[own.r, own.g, own.b, 255]);
            continue;
        }
        let other = nes_color(usize::from(partner & 0x3F));
        rgba.extend_from_slice(&[
            mix(own.r, other.r),
            mix(own.g, other.g),
            mix(own.b, other.b),
            255,
        ]);
    }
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
    /// `ZAXNES_BLEND_LOG`'s counts, none without the variable.
    diagnostic: Option<Box<Diagnostic>>,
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
    /// next, owner's savestate of the manor), and some sprites do too (owner's movie): a pixel
    /// whose entry is not a sprite's, or changed since the frame before, is mixed with the same
    /// pixel the frame before; the background moves little. Every frame in `frames` is the
    /// core's, so the frame before is always the one just before, whatever pace the display
    /// reads frames at (the owner still saw the background flicker at 120 Hz while the
    /// application kept it). A sprite pixel is mixed by its entry only where its colour is
    /// still its entry's (the overscan or a margin may have replaced it). `indices`, `emphasis`
    /// and `rgb` as in [`Self::apply`].
    pub fn apply_entries(
        &mut self,
        (indices, emphasis): (&[u8], &[u8]),
        frames: &EntryFrames<'_>,
        overlay: &[u8],
        rgb: &mut Vec<u8>,
    ) {
        let [palette, before] = frames.palettes;
        self.palettes = Some((palette, before));
        let _ = before;
        self.current.clear();
        self.previous.clear();
        if indices.is_empty() || frames.entries.len() != indices.len() {
            if let Some(diagnostic) = self.diagnostic() {
                diagnostic.skipped += 1;
                diagnostic.calls += 1;
                diagnostic.report();
            }
            return;
        }
        let mut kinds = self
            .diagnostic()
            .map(|diagnostic| std::mem::take(&mut diagnostic.kinds));
        if let Some(kinds) = kinds.as_mut() {
            kinds.clear();
            kinds.resize(indices.len(), 2);
        }
        let mut colours = std::mem::take(&mut self.scratch);
        colours_of(indices, emphasis, rgb, &mut colours);
        let with_emphasis = emphasis.len() == indices.len();
        let colour = |index: u8, at: usize| {
            let index = usize::from(index & 0x3F);
            match emphasis.get(at) {
                Some(&bits) if with_emphasis && bits != 0 => nes_color_emphasized(index, bits),
                _ => nes_color(index),
            }
        };
        let previous = (frames.partner_pixels.len() == indices.len()
            && frames.previous_entries.len() == indices.len())
        .then_some((frames.partner_pixels, frames.previous_entries));
        for (at, (&index, &entry)) in indices.iter().zip(frames.entries).enumerate() {
            // A pixel the overscan left out (`HIDDEN_PIXEL`) is not drawn: nothing to mix.
            if index == zax_render::interop::HIDDEN_PIXEL {
                if let Some(kinds) = kinds.as_mut() {
                    kinds[at] = 3;
                }
                continue;
            }
            // The smooth scrolling drew this pixel's sprite apart ([`mix_overlay`]): what is
            // left here is the background under it, which the core's partner does not describe.
            if overlay
                .get(at)
                .is_some_and(|&sprite| sprite != zax_render::interop::HIDDEN_PIXEL)
            {
                continue;
            }
            // A sprite pixel: its entry's colour in the other half where the core gives it (as
            // the palette stood at that point of the picture), else as the palette ended.
            let by_entry = (0x10..0x20).contains(&entry);
            let partner = if by_entry && previous.is_none() {
                if palette[usize::from(entry)] & 0x3F != index & 0x3F {
                    continue;
                }
                frames.partner_palette[usize::from(entry)]
            } else if let Some((partners, _)) = previous {
                partners[at]
            } else {
                continue;
            };
            if partner == 0xFF {
                continue;
            }
            if let Some(kinds) = kinds.as_mut() {
                kinds[at] = u8::from(!by_entry);
            }
            if let Some(diagnostic) = self.diagnostic.as_mut() {
                diagnostic.detail.resize(indices.len(), [0; 4]);
                diagnostic.detail[at] = [
                    index,
                    partner,
                    entry,
                    previous.map_or(0xEE, |(_, entries)| entries[at]),
                ];
            }
            if partner & 0x3F == index & 0x3F {
                continue;
            }
            let partner = colour(partner, at);
            let pixel = &mut colours[at * 3..at * 3 + 3];
            pixel[0] = mix(pixel[0], partner.r);
            pixel[1] = mix(pixel[1], partner.g);
            pixel[2] = mix(pixel[2], partner.b);
        }
        rgb.clear();
        rgb.extend_from_slice(&colours);
        if let (Some(kinds), Some(diagnostic)) = (kinds, self.diagnostic()) {
            diagnostic.kinds = kinds;
            diagnostic.observe(&colours);
        }
        self.scratch = colours;
    }

    /// The diagnostic of `ZAXNES_BLEND_LOG`, created the first time when the variable is set.
    fn diagnostic(&mut self) -> Option<&mut Diagnostic> {
        static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*WANTED.get_or_init(|| std::env::var_os("ZAXNES_BLEND_LOG").is_some()) {
            return None;
        }
        Some(self.diagnostic.get_or_insert_with(Box::default))
    }
}

/// Lot FRAME-BLEND, `ZAXNES_BLEND_LOG` (a diagnostic for the owner's tests, off otherwise): every
/// 120 calls of [`FrameBlend::apply_entries`], a log line with the pixels of the mixed picture
/// that still alternate (a pixel back to its colour of two pictures ago, not to the last one's),
/// by how they were mixed: by their palette entry, with the frame before, not at all.
#[derive(Debug, Default)]
struct Diagnostic {
    calls: u32,
    skipped: u32,
    /// The last two different mixed pictures, the newest first.
    shown: [Vec<u8>; 2],
    pictures: u32,
    kinds: Vec<u8>,
    /// Per pixel: its index, its partner, its entry and the entry the frame before.
    detail: Vec<[u8; 4]>,
    sample: Option<String>,
    alternating: [u64; 3],
    worst: usize,
}

impl Diagnostic {
    fn observe(&mut self, picture: &[u8]) {
        self.calls += 1;
        if picture != self.shown[0].as_slice() {
            if self.shown[1].len() == picture.len() && self.shown[0].len() == picture.len() {
                let mut count = 0;
                for at in 0..picture.len() / 3 {
                    let range = at * 3..at * 3 + 3;
                    if self.kinds.get(at) != Some(&3)
                        && picture[range.clone()] == self.shown[1][range.clone()]
                        && picture[range.clone()] != self.shown[0][range]
                    {
                        count += 1;
                        let kind = usize::from(self.kinds.get(at).copied().unwrap_or(2).min(2));
                        self.alternating[kind] += 1;
                        if self.sample.is_none() {
                            if let Some(d) = self.detail.get(at) {
                                self.sample = Some(format!(
                                    "pixel ({}, {}) index {:02X} partner {:02X} entry {:02X} entry before {:02X}",
                                    at % 256,
                                    at / 256,
                                    d[0],
                                    d[1],
                                    d[2],
                                    d[3]
                                ));
                            }
                        }
                    }
                }
                self.worst = self.worst.max(count);
            }
            self.pictures += 1;
            self.shown.swap(0, 1);
            self.shown[0].clear();
            self.shown[0].extend_from_slice(picture);
        }
        self.report();
    }

    fn report(&mut self) {
        if self.calls < 120 {
            return;
        }
        crate::app_log::line(&format!(
            "frame blend: {} calls, {} new pictures, {} skipped (picture and entries of different sizes); \
             alternating pixels by entry {}, with the frame before {}, unmixed {}; worst picture {}",
            self.calls,
            self.pictures,
            self.skipped,
            self.alternating[0],
            self.alternating[1],
            self.alternating[2],
            self.worst
        ));
        if let Some(sample) = self.sample.take() {
            crate::app_log::line(&format!("frame blend: {sample}"));
        }
        self.calls = 0;
        self.skipped = 0;
        self.pictures = 0;
        self.alternating = [0; 3];
        self.worst = 0;
    }
}

/// Lot FRAME-BLEND: what the core keeps of the last two frames for [`FrameBlend::apply_entries`]
/// (`zax_nes::NesCore::pixel_entries` and `previous_entry_frame`).
#[derive(Debug, Clone, Copy)]
pub struct EntryFrames<'a> {
    /// The palette entry of each pixel of the frame shown, `0xFF` where none.
    pub entries: &'a [u8],
    /// The palettes of the frame shown and of the one before.
    pub palettes: [[u8; 32]; 2],
    /// The entries of the frame before.
    pub previous_entries: &'a [u8],
    /// The other half of each pixel's colour and of each palette entry, `0xFF` for none
    /// (`zax_nes::NesCore::entry_partners`: the last different colour of the last few frames,
    /// the background read where it was before its scroll).
    pub partner_pixels: &'a [u8],
    pub partner_palette: [u8; 32],
}

/// The equal mix of two channels as the eye sees two frames shown in turn: the mean of their
/// squares, `floor(sqrt((a² + b²) / 2))`, MesenMXM's `FrameBlenderFilter` (the filter that ships
/// with Former Dawn). The plain mean `(a + b) / 2` mixes in gamma space and comes out darker,
/// black over a colour most of all: an outline black on one half and brown on the other gave a
/// dark band round the character that MesenMXM does not show (2026-12-17).
fn mix(a: u8, b: u8) -> u8 {
    let squares = (u32::from(a) * u32::from(a) + u32::from(b) * u32::from(b)) >> 1;
    ROOTS[usize::try_from(squares).unwrap_or(0)]
}

/// `ROOTS[n]` is `floor(sqrt(n))` for every `n` up to 255².
static ROOTS: [u8; 65_026] = {
    let mut table = [0u8; 65_026];
    let mut root = 0usize;
    let mut n = 0usize;
    while n < table.len() {
        if (root + 1) * (root + 1) <= n {
            root += 1;
        }
        #[allow(clippy::cast_possible_truncation)]
        {
            table[n] = root as u8;
        }
        n += 1;
    }
    table
};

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
        let squares = (f64::from(a) * f64::from(a) + f64::from(b) * f64::from(b)) / 2.0;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let root = squares.sqrt() as u8;
        root
    }

    #[test]
    fn the_mix_is_the_mean_of_squares() {
        assert_eq!(mix(0, 0), 0);
        assert_eq!(mix(255, 255), 255);
        assert_eq!(mix(0, 0x46), 0x31);
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                assert_eq!(mix(a, b), mixed(a, b), "{a} {b}");
            }
        }
    }

    #[test]
    fn the_settings_choose_the_mode() {
        assert_eq!(FlickerFix::from_setting(0), FlickerFix::Off);
        assert_eq!(FlickerFix::from_setting(1), FlickerFix::PaletteMix);
        assert_eq!(FlickerFix::from_setting(2), FlickerFix::FrameBlend);
        for fix in [FlickerFix::Off, FlickerFix::PaletteMix, FlickerFix::FrameBlend] {
            assert_eq!(Mode::of(true, fix), Mode::Always);
        }
        assert_eq!(Mode::of(false, FlickerFix::Off), Mode::Off);
        assert_eq!(Mode::of(false, FlickerFix::PaletteMix), Mode::Auto);
        assert_eq!(Mode::of(false, FlickerFix::FrameBlend), Mode::Auto);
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
        // Pixel 0: a sprite drawn with entry 0x11, which alternates 0x07 / 0x0F. Pixel 1: a
        // background pixel whose tile alternates entries 0x05 (0x18) and 0x0D (0x17). Pixel 2:
        // without an entry, steady. Pixel 3: tagged 0x11, replaced by the overscan.
        let mut palette = [0u8; 32];
        let mut before = palette;
        palette[0x11] = 0x07;
        before[0x11] = 0x0F;
        let picture = [0x07, 0x18, 0x21, 0x0D];
        let entries = [0x11, 0x05, 0xFF, 0x11];
        let previous_picture = [0x0F, 0x17, 0x21, 0x0D];
        let previous_entries = [0x11, 0x0D, 0xFF, 0x11];
        let mut partner_palette = [0xFF; 32];
        partner_palette[0x11] = 0x0F;
        // The core gives the sprite pixel its entry's colour in the other half (0x0F), the
        // background pixel its paired pixel (0x17), nothing for the rest.
        let partner_pixels = [0x0F, 0x17, 0xFF, 0xFF];
        let _ = previous_picture;
        let frames = EntryFrames {
            entries: &entries,
            palettes: [palette, before],
            previous_entries: &previous_entries,
            partner_pixels: &partner_pixels,
            partner_palette,
        };
        blend.apply_entries((&picture, &[]), &frames, &[], &mut rgb);
        let pair = |a: u8, b: u8| {
            let (one, two) = (nes_color(usize::from(a)), nes_color(usize::from(b)));
            [
                mixed(one.r, two.r),
                mixed(one.g, two.g),
                mixed(one.b, two.b),
            ]
        };
        assert_eq!(&rgb[..3], &pair(0x07, 0x0F));
        assert_eq!(&rgb[3..6], &pair(0x18, 0x17));
        let plain = nes_color(0x21);
        assert_eq!(&rgb[6..9], &[plain.r, plain.g, plain.b]);
        let replaced = nes_color(0x0D);
        assert_eq!(&rgb[9..12], &[replaced.r, replaced.g, replaced.b]);
    }

    #[test]
    fn the_boards_that_dither() {
        assert!(board_dithers(800, 0) && board_dithers(801, 3));
        assert!(board_dithers(128, 0) && board_dithers(220, 1));
        assert!(!board_dithers(128, 1) && !board_dithers(220, 0) && !board_dithers(4, 0));
    }

    #[test]
    fn the_mix_starts_after_eight_flips_and_stops_after_eight_holds() {
        let mut watch = DitherWatch::default();
        let mut half = false;
        // The first look has nothing to compare with, then 7 flips: not yet.
        for _ in 0..8 {
            assert_eq!(watch.update(Some(half), 1), None);
            half = !half;
        }
        assert!(!watch.active());
        assert_eq!(watch.update(Some(half), 1), Some(true));
        // A lagged frame (the same half twice) does not stop it, nor two emulated at once.
        assert_eq!(watch.update(Some(half), 1), None);
        assert_eq!(watch.update(Some(!half), 1), None);
        assert_eq!(watch.update(Some(!half), 2), None);
        assert_eq!(watch.update(Some(!half), 0), None);
        assert!(watch.active());
        // Four frames the game lags do not stop it; eight without a flip do.
        for _ in 0..7 {
            assert_eq!(watch.update(Some(!half), 1), None);
        }
        assert_eq!(watch.update(Some(!half), 1), Some(false));
        // A board without a phase never starts it.
        let mut none = DitherWatch::default();
        for _ in 0..20 {
            assert_eq!(none.update(None, 1), None);
        }
        assert!(!watch.reset() && !none.reset());
    }
}
