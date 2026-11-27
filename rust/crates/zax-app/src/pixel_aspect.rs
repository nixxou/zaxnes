//! The shape of a console pixel (Rust-only, lot SCALING, owner request of 2026-11-27):
//! `video.pixel_aspect`, the width of a pixel over its height, which the scene is drawn that
//! much wider with, the 2D picture and the 3D scene alike (`SceneState::pixel_aspect`).
//!
//! The console draws a dot every 4 master clock cycles. A television samples a square pixel at
//! about 12.27 MHz in NTSC and 14.75 MHz in PAL; the NES dot clock is 5.37 MHz in NTSC and
//! 5.32 MHz in PAL, so a dot covers 8:7 of a square pixel in NTSC and about 1.386 in PAL (and on
//! a Dendy, whose dot clock is the PAL one). These are the ratios BeesNES gives its NTSC and PAL
//! PPUs, as the width of the whole 256 x 240 picture over its height: 128 / 105 and
//! 9440000 / 6384411.

/// The NTSC pixel aspect: 8:7.
pub const NTSC: f32 = 8.0 / 7.0;

/// The PAL (and Dendy) pixel aspect: BeesNES's 9440000 / 6384411 for the 256 x 240 picture,
/// times 240 / 256.
#[allow(clippy::cast_possible_truncation)] // A constant, rounded once.
pub const PAL: f32 = (9_440_000.0_f64 * 240.0 / (6_384_411.0 * 256.0)) as f32;

/// What `video.pixel_aspect` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// The console's own for the game's region: [`NTSC`] or [`PAL`].
    Auto,
    /// [`NTSC`], whatever the region.
    Ntsc,
    /// Square pixels, 3dSen's.
    Square,
    /// The visible console picture (without the widescreen margins) made 4:3.
    FourThree,
    /// The visible picture stretched to the view.
    Stretch,
}

impl Choice {
    /// The choice `video.pixel_aspect` holds (Auto for an unknown value).
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            1 => Self::Ntsc,
            2 => Self::Square,
            3 => Self::FourThree,
            4 => Self::Stretch,
            _ => Self::Auto,
        }
    }

    /// The aspect when it does not depend on what is shown: `None` for 4:3 and Stretch.
    #[must_use]
    pub const fn fixed(self, ntsc: bool) -> Option<f32> {
        match self {
            Self::Auto if ntsc => Some(NTSC),
            Self::Auto => Some(PAL),
            Self::Ntsc => Some(NTSC),
            Self::Square => Some(1.0),
            Self::FourThree | Self::Stretch => None,
        }
    }

    /// The aspect the widescreen margin is computed with: the one in force for the fixed
    /// choices, 4:3 for a console picture `rows` high and 256 wide, and square pixels for
    /// Stretch (the margin fills the view, there is nothing left to stretch).
    #[must_use]
    pub fn for_widescreen(self, ntsc: bool, rows: f32) -> f32 {
        match self.fixed(ntsc) {
            Some(aspect) => aspect,
            None if self == Self::FourThree => four_three(rows, 256.0),
            None => 1.0,
        }
    }

    /// The aspect in force for a picture `picture` (columns, rows) as the view frames it, the
    /// console's `columns` (without the widescreen margins), in a view `view` (width, height).
    #[must_use]
    pub fn in_force(self, ntsc: bool, picture: (f32, f32), columns: f32, view: (f32, f32)) -> f32 {
        let aspect = match self.fixed(ntsc) {
            Some(aspect) => aspect,
            None if self == Self::FourThree => four_three(picture.1, columns),
            None if view.1 > 0.0 && picture.0 > 0.0 => view.0 / view.1 * picture.1 / picture.0,
            None => 1.0,
        };
        if aspect.is_finite() && aspect > 0.0 {
            aspect
        } else {
            1.0
        }
    }
}

/// The pixel aspect that makes `columns` x `rows` pixels 4:3.
fn four_three(rows: f32, columns: f32) -> f32 {
    if columns > 0.0 {
        4.0 / 3.0 * rows / columns
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_region_ratios_are_beesnes_ones() {
        // The whole 256 x 240 picture: 128 / 105 in NTSC, 9440000 / 6384411 in PAL.
        assert!((NTSC * 256.0 / 240.0 - 128.0 / 105.0).abs() < 1e-6);
        assert!((PAL * 256.0 / 240.0 - 9_440_000.0 / 6_384_411.0).abs() < 1e-6);
        assert!((PAL - 1.386_19).abs() < 1e-4);
    }

    #[test]
    fn auto_follows_the_region() {
        assert_eq!(Some(NTSC), Choice::Auto.fixed(true));
        assert_eq!(Some(PAL), Choice::Auto.fixed(false));
        assert_eq!(Some(NTSC), Choice::Ntsc.fixed(false));
        assert_eq!(Some(1.0), Choice::Square.fixed(true));
        assert_eq!(Choice::Auto, Choice::from_setting(9));
    }

    #[test]
    fn four_three_makes_the_console_picture_four_three() {
        // 224 rows: 7:6, the NES Mini's; 240 rows: 5:4.
        let aspect = Choice::FourThree.in_force(true, (256.0, 224.0), 256.0, (1920.0, 1080.0));
        assert!((aspect - 7.0 / 6.0).abs() < 1e-6);
        let aspect = Choice::FourThree.in_force(true, (352.0, 240.0), 256.0, (1920.0, 1080.0));
        assert!((aspect - 1.25).abs() < 1e-6, "widescreen margins left out");
    }

    #[test]
    fn stretch_fills_the_view() {
        let aspect = Choice::Stretch.in_force(true, (256.0, 240.0), 256.0, (1920.0, 1080.0));
        assert!((256.0 * aspect / 240.0 - 16.0 / 9.0).abs() < 1e-5);
        assert!((Choice::Stretch.for_widescreen(true, 240.0) - 1.0).abs() < f32::EPSILON);
        // An empty view keeps square pixels.
        let aspect = Choice::Stretch.in_force(true, (256.0, 240.0), 256.0, (0.0, 0.0));
        assert!((aspect - 1.0).abs() < f32::EPSILON);
    }
}
