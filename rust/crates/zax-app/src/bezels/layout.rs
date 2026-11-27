//! Where a bezel goes in a view (lot BEZELS, owner rules of 2026-11-27).
//!
//! The bezel is scaled to the height of the view; its 4:3 area holds the picture, at the bezel's
//! own scale. Its two sides fill what is left of the width: at their own width on a view as wide
//! as the bezel (16:9 for the project's), stretched on a wider view up to [`MAX_STRETCH`] times,
//! with black bars beyond; narrowed on a narrower one down to [`MIN_SHRINK`] times their width,
//! with no bezel at all beyond (4:3, portrait). Each view is laid out on its own: an eye of the
//! side-by-side output has its own (an eye of Half SBS is laid out at the window's size and
//! squeezed with its picture).

use super::geometry::{Geometry, Rect};

/// How much wider than their own width the sides may be stretched.
pub const MAX_STRETCH: f32 = 2.0;

/// How much narrower than their own width the sides may be.
pub const MIN_SHRINK: f32 = 0.5;

/// A bezel laid out in a view, in pixels of the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Where the bezel's 4:3 area goes: the picture when the rim passes over it.
    pub picture: Rect,
    /// Where its hole goes, the 4:3 area less the rim where it is thinnest on each side: the
    /// picture when it goes inside the rim, which then hides nothing of it there (owner
    /// request).
    pub hole: Rect,
    /// Where its left side goes.
    pub left: Rect,
    /// Where its right side goes.
    pub right: Rect,
    /// The black bars left and right of the sides, each this wide (0 when none).
    pub bar: usize,
}

impl Layout {
    /// The whole bezel, sides included: what its scaled picture covers.
    #[must_use]
    pub const fn bezel(&self) -> Rect {
        Rect {
            x: self.left.x,
            y: self.picture.y,
            width: self.right.right() - self.left.x,
            height: self.picture.height,
        }
    }
}

/// Where `geometry`'s bezel goes in a view of `width` x `height`; `None` when the view is too
/// narrow for it (its sides would shrink below [`MIN_SHRINK`]) or empty.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)] // Pixel counts of a screen, far below 2^24.
pub fn lay_out(geometry: &Geometry, width: usize, height: usize) -> Option<Layout> {
    if width == 0 || height == 0 || geometry.height == 0 {
        return None;
    }
    let scale = height as f32 / geometry.height as f32;
    let picture_width = (geometry.picture.width as f32 * scale).round() as usize;
    if picture_width > width {
        return None;
    }
    let own_side = geometry.picture.x as f32 * scale;
    let room = (width - picture_width) / 2;
    let side = if own_side <= 0.0 {
        0
    } else {
        let ratio = room as f32 / own_side;
        if ratio < MIN_SHRINK {
            return None;
        }
        (own_side * ratio.min(MAX_STRETCH)).round() as usize
    }
    .min(room);
    let bar = room - side;
    let x = bar + side;
    let at = |offset: usize| (offset as f32 * scale).round() as usize;
    let hole = Rect {
        x: x + at(geometry.hole.x - geometry.picture.x),
        y: at(geometry.hole.y),
        width: at(geometry.hole.width).min(picture_width),
        height: at(geometry.hole.height).min(height),
    };
    Some(Layout {
        hole,
        picture: Rect {
            x,
            y: 0,
            width: picture_width,
            height,
        },
        left: Rect {
            x: bar,
            y: 0,
            width: side,
            height,
        },
        right: Rect {
            x: x + picture_width,
            y: 0,
            width: side,
            height,
        },
        bar,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The project's 1920 x 1080 bezel: its 4:3 area x 240 to 1679.
    fn full_hd() -> Geometry {
        Geometry {
            width: 1920,
            height: 1080,
            picture: Rect {
                x: 240,
                y: 0,
                width: 1440,
                height: 1080,
            },
            hole: Rect {
                x: 272,
                y: 18,
                width: 1377,
                height: 1042,
            },
            rim_pixels: 0,
            rim_in_hole: 0,
            clear_outside: 0,
        }
    }

    #[test]
    fn a_16_9_view_takes_the_bezel_as_it_is() {
        let layout = lay_out(&full_hd(), 1280, 720).unwrap();
        assert_eq!((160, 960), (layout.picture.x, layout.picture.width));
        assert_eq!((0, 160), (layout.left.x, layout.left.width));
        assert_eq!((1120, 160), (layout.right.x, layout.right.width));
        assert_eq!(0, layout.bar);
        assert_eq!(1280, layout.bezel().width);
        // The hole x 272 to 1648, y 18 to 1059 of the bezel, at two thirds.
        assert_eq!(
            Rect {
                x: 181,
                y: 12,
                width: 918,
                height: 695
            },
            layout.hole
        );
    }

    /// A phone of 19.5:9 (2340 x 1080): the sides stretched to the edges.
    #[test]
    fn a_wider_view_stretches_the_sides() {
        let layout = lay_out(&full_hd(), 2340, 1080).unwrap();
        assert_eq!((450, 1440), (layout.picture.x, layout.picture.width));
        assert_eq!((0, 450), (layout.left.x, layout.left.width));
        assert_eq!(0, layout.bar);
    }

    /// 32:9: the sides stretched twice, black bars beyond.
    #[test]
    fn a_very_wide_view_has_bars() {
        let layout = lay_out(&full_hd(), 3840, 1080).unwrap();
        assert_eq!((480, 480), (layout.left.width, layout.right.width));
        assert_eq!(720, layout.bar);
        assert_eq!((720, 1200), (layout.left.x, layout.picture.x));
        assert_eq!(3120, layout.right.right());
    }

    /// 16:10 keeps a bezel with narrower sides; 4:3 and portrait have none.
    #[test]
    fn a_narrower_view_shrinks_the_sides_then_drops_the_bezel() {
        let layout = lay_out(&full_hd(), 1680, 1050).unwrap();
        assert_eq!(1400, layout.picture.width);
        assert_eq!(140, layout.left.width);
        assert_eq!(None, lay_out(&full_hd(), 1440, 1080));
        assert_eq!(None, lay_out(&full_hd(), 1080, 2340));
        assert_eq!(None, lay_out(&full_hd(), 0, 0));
    }

    /// An eye of Full SBS on a 1920 x 1080 window is 960 x 1080: no room for the sides.
    #[test]
    fn an_eye_of_full_sbs_is_laid_out_on_its_own() {
        assert_eq!(None, lay_out(&full_hd(), 960, 1080));
        // An eye of Half SBS is laid out at the window's size, then squeezed with its picture.
        assert!(lay_out(&full_hd(), 1920, 1080).is_some());
    }
}
