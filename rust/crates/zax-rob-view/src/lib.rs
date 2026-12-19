//! The virtual R.O.B. (lot ROB, `docs/rd/ROB-EVALUATION.md`) drawn in software, so that it
//! shows the same with every renderer and every front end: the application draws its picture
//! beside the game (`zax-app/src/rob`), the libretro core puts it on the right of the game's
//! picture (lot LIBRETRO-PORTABLE L4).
//!
//! - [`model`]: the robot's and its accessories' model, embedded.
//! - [`raster`]: the triangles filled into a picture, with a depth buffer.
//! - [`view`]: the scene posed from `zax_nes::rob`, its camera and the player's hand.

pub mod model;
pub mod raster;
pub mod view;

/// A picture drawn: RGBA, row after row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    /// Whether the pixels fill the size exactly.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        self.width > 0
            && self.height > 0
            && usize::try_from(u64::from(self.width) * u64::from(self.height) * 4)
                .is_ok_and(|size| size == self.rgba.len())
    }
}

/// The share of the view's width the game keeps while the robot is shown: a 4:3 picture as
/// tall as the view, but never more than this share, so that the robot keeps some room.
const GAME_SHARE_MAX: f32 = 0.62;

/// The width of the game's view, out of a view of `width` by `height`, when the robot is shown
/// on its right.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // Screen sizes.
pub fn game_width(width: i32, height: i32) -> i32 {
    let four_three = (height as f32 * 4.0 / 3.0).round() as i32;
    let most = (width as f32 * GAME_SHARE_MAX).round() as i32;
    four_three.min(most).clamp(1, width.max(1))
}
