//! Where a bezel and the picture go in a view (lot BEZELS, owner rules of 2026-11-27).
//!
//! Owner, 2026-11-28: the bezel never moves nor resizes the picture. The application gives the
//! picture's own height (where it is without a bezel) and moves the layout onto it
//! ([`Layout::centred_on`]); what follows lays the bezel out around that picture.
//!
//! The picture goes in the bezel's hole (the rim around it, where it is thinnest: it hides
//! nothing of the picture there) or in its 4:3 area (the rim over it, or hidden). By default the
//! bezel is scaled to the height of the view; a picture of a height of its own (the integer
//! scaling to come, `docs/SCALING-PLAN.md`) scales the bezel to it instead, which can leave black
//! bands above and below, or put the bezel's top and bottom out of the view. The picture keeps
//! the aspect it is given (its pixel aspect and what the overscan leaves), centred where it
//! goes.
//!
//! The bezel's 4:3 area is narrowed to the picture (owner request, 2026-11-27): a picture
//! narrower than 4:3 (square pixels, overscan) would leave black inside the screen, so the area
//! is squeezed across until the picture fills the hole (or the area), down to [`MIN_SQUEEZE`]
//! times its width, the picture centred in black beyond. A picture wider than 4:3 keeps the area
//! as it is.
//!
//! The bezel's two sides fill what is left of the width: at their own width on a view as wide as
//! the bezel (16:9 for the project's), stretched on a wider view up to [`MAX_STRETCH`] times,
//! with black bars beyond; narrowed on a narrower one down to [`MIN_SHRINK`] times their width,
//! with no bezel at all beyond (4:3, portrait). Each view is laid out on its own: an eye of the
//! side-by-side output has its own (an eye of Half SBS is laid out at the window's size and
//! squeezed with its picture).

use super::geometry::Geometry;

/// How much wider than their own width the sides may be stretched (owner, 2026-11-27: little
/// more than a 16:9 view needs once the area is squeezed to a square-pixel picture, about 1.4).
pub const MAX_STRETCH: f32 = 1.8;

/// How much narrower than its own width the 4:3 area may be squeezed to the picture.
pub const MIN_SQUEEZE: f32 = 0.7;

/// How much wider than its own width the 4:3 area may be made for a picture wider than it.
pub const MAX_WIDEN: f32 = 1.2;

/// How much narrower than their own width the sides may be.
pub const MIN_SHRINK: f32 = 0.5;

/// Where the rim goes (`video.bezel_rim`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rim {
    /// Around the picture: the picture fills the hole.
    Around,
    /// Over the picture's edges: the picture fills the 4:3 area.
    Over,
    /// Taken off: the picture fills the 4:3 area.
    Hidden,
}

impl Rim {
    /// The rim `video.bezel_rim` asks for.
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            1 => Self::Over,
            2 => Self::Hidden,
            _ => Self::Around,
        }
    }
}

/// What the picture to show is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    /// Its width over its height, as shown (its pixel aspect, what the overscan leaves).
    pub aspect: f32,
    /// Its height in pixels of the view when it has one of its own (an integer scaling), else
    /// `None`: as high as the bezel lets it in the view.
    pub height: Option<i32>,
}

impl Picture {
    /// A picture of `aspect`, as high as the view lets it.
    #[must_use]
    pub const fn filling(aspect: f32) -> Self {
        Self {
            aspect,
            height: None,
        }
    }
}

/// A rectangle of the view, in pixels; it may start above or left of the view, or end past it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// Its left column.
    pub x: i32,
    /// Its top row.
    pub y: i32,
    /// Its width.
    pub width: i32,
    /// Its height.
    pub height: i32,
}

impl Place {
    /// The column just right of it.
    #[must_use]
    pub const fn right(&self) -> i32 {
        self.x + self.width
    }

    /// The row just under it.
    #[must_use]
    pub const fn bottom(&self) -> i32 {
        self.y + self.height
    }
}

/// A bezel and its picture laid out in a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Where the bezel's 4:3 area goes.
    pub area: Place,
    /// Where its hole goes, the 4:3 area less the rim where it is thinnest on each side.
    pub hole: Place,
    /// Where the picture goes.
    pub picture: Place,
    /// Where the bezel's left side goes.
    pub left: Place,
    /// Where its right side goes.
    pub right: Place,
    /// The black bars left of the left side and right of the right one, each this wide (0 when
    /// none).
    pub side_bar: i32,
}

impl Layout {
    /// The same layout moved so that its picture is centred on `picture` (the place the picture
    /// has without a bezel, which the bezel never changes: rounding can put the layout's own a
    /// pixel off).
    #[must_use]
    ///
    /// A bezel that covers the view's whole height (`view_height`) keeps covering it: its
    /// opening is not quite centred in it, and moving it the pixel or two that takes would
    /// leave a line of the view bare at the top or the bottom (owner remark, 2026-11-28).
    pub fn centred_on(self, picture: Place, view_height: i32) -> Self {
        let dx = (2 * picture.x + picture.width - 2 * self.picture.x - self.picture.width) / 2;
        let mut dy = (2 * picture.y + picture.height - 2 * self.picture.y - self.picture.height) / 2;
        if self.area.y <= 0 && self.area.bottom() >= view_height {
            dy = dy.clamp(view_height - self.area.bottom(), -self.area.y);
        }
        let moved = |place: Place| Place {
            x: place.x + dx,
            y: place.y + dy,
            width: place.width,
            height: place.height,
        };
        Self {
            area: moved(self.area),
            hole: moved(self.hole),
            picture: moved(self.picture),
            left: moved(self.left),
            right: moved(self.right),
            side_bar: self.side_bar,
        }
    }

    /// The whole bezel, sides included: what its scaled picture covers.
    #[must_use]
    pub const fn bezel(&self) -> Place {
        Place {
            x: self.left.x,
            y: self.area.y,
            width: self.right.right() - self.left.x,
            height: self.area.height,
        }
    }
}

/// Where the picture fits in `geometry`'s bezel: its rows and its height, in the bezel's pixels.
fn target(geometry: &Geometry, rim: Rim) -> (usize, usize, usize, usize) {
    match rim {
        Rim::Around => (
            geometry.opening.x,
            geometry.opening.y,
            geometry.opening.width,
            geometry.opening.height,
        ),
        Rim::Over | Rim::Hidden => (
            geometry.picture.x,
            geometry.picture.y,
            geometry.picture.width,
            geometry.picture.height,
        ),
    }
}

/// Where `geometry`'s bezel and `picture` go in a view of `width` x `height`; `None` when the
/// view is too narrow for the bezel (its sides would shrink below [`MIN_SHRINK`]) or empty.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)] // Pixel counts of a screen, far below 2^24.
pub fn lay_out(
    geometry: &Geometry,
    width: i32,
    height: i32,
    rim: Rim,
    picture: Picture,
) -> Option<Layout> {
    if width <= 0
        || height <= 0
        || geometry.height == 0
        || picture.aspect.is_nan()
        || picture.aspect <= 0.0
    {
        return None;
    }
    let (target_x, target_y, target_width, target_height) = target(geometry, rim);
    // Owner, 2026-11-28: the bezel around the picture as large as it is on the screen. A picture
    // up to the view's height keeps the whole bezel in the view, its rim always shown: around a
    // smaller picture (an integer scaling, a 3D camera drawn back) the bezel wraps it; on one
    // as high as the view, the rim passes over its top and bottom rows. A larger one (a 3D
    // camera drawn in) enlarges the bezel with it, past the view's edges.
    let fit = height as f32 / geometry.height as f32;
    let wanted = picture.height.filter(|wanted| *wanted > 0);
    let scale = match wanted {
        Some(wanted) if wanted > height => fit * wanted as f32 / height as f32,
        Some(wanted) if target_height > 0 => fit.min(wanted as f32 / target_height as f32),
        _ => fit,
    };
    let zoomed = scale > fit * 1.0001;
    let at = |pixels: usize| (pixels as f32 * scale).round() as i32;
    let bezel_height = at(geometry.height);
    let top = (height - bezel_height) / 2;
    let picture_height = wanted.unwrap_or_else(|| at(target_height));
    let picture_width = (picture_height as f32 * picture.aspect).round() as i32;
    // Across, the opening (or the area) is fitted to the picture's width.
    let squeeze = if target_width == 0 {
        1.0
    } else {
        (picture_width as f32 / (target_width as f32 * scale)).clamp(MIN_SQUEEZE, MAX_WIDEN)
    };
    let across = |pixels: usize| (pixels as f32 * scale * squeeze).round() as i32;
    let area_width = across(geometry.picture.width);
    if area_width > width && !zoomed {
        return None;
    }
    let own_side = geometry.picture.x as f32 * scale;
    let room = (width - area_width) / 2;
    let side = if own_side <= 0.0 {
        0
    } else if zoomed {
        // Drawn in: the sides at their own width, wherever they fall.
        own_side.round() as i32
    } else {
        let ratio = room as f32 / own_side;
        if ratio < MIN_SHRINK {
            return None;
        }
        ((own_side * ratio.min(MAX_STRETCH)).round() as i32).min(room)
    };
    let side_bar = (room - side).max(0);
    let area_x = room;
    let in_bezel = |x: usize, y: usize, w: usize, h: usize| Place {
        x: area_x + across(x) - across(geometry.picture.x),
        y: top + at(y),
        width: across(w),
        height: at(h),
    };
    let area = Place {
        x: area_x,
        y: top,
        width: area_width,
        height: bezel_height,
    };
    let hole = in_bezel(
        geometry.hole.x,
        geometry.hole.y,
        geometry.hole.width,
        geometry.hole.height,
    );
    let goes = in_bezel(target_x, target_y, target_width, target_height);
    let picture = Place {
        x: goes.x + (goes.width - picture_width) / 2,
        y: goes.y + (goes.height - picture_height) / 2,
        width: picture_width,
        height: picture_height,
    };
    Some(Layout {
        area,
        hole,
        picture,
        left: Place {
            x: area_x - side,
            y: top,
            width: side,
            height: bezel_height,
        },
        right: Place {
            x: area_x + area_width,
            y: top,
            width: side,
            height: bezel_height,
        },
        side_bar,
    })
}

#[cfg(test)]
mod tests {
    use super::super::geometry::Rect;
    use super::*;

    /// The project's 1920 x 1080 bezel: its 4:3 area x 240 to 1679, its hole x 272 to 1648 and
    /// y 18 to 1059.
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
            opening: Rect {
                x: 272,
                y: 18,
                width: 1377,
                height: 1042,
            },
            rim_in_hole: 0,
            clear_outside: 0,
        }
    }

    /// The 2D picture today: 256 x 240 square pixels.
    const SQUARE: Picture = Picture::filling(256.0 / 240.0);

    /// A 4:3 picture: the bezel's area as it is.
    const FOUR_THREE: Picture = Picture::filling(4.0 / 3.0);

    fn place(x: i32, y: i32, width: i32, height: i32) -> Place {
        Place {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_16_9_view_takes_the_bezel_as_it_is() {
        let layout = lay_out(&full_hd(), 1280, 720, Rim::Over, FOUR_THREE).unwrap();
        assert_eq!(place(160, 0, 960, 720), layout.area);
        assert_eq!(place(0, 0, 160, 720), layout.left);
        assert_eq!(place(1120, 0, 160, 720), layout.right);
        assert_eq!(0, layout.side_bar);
        assert_eq!(place(0, 0, 1280, 720), layout.bezel());
        assert_eq!(place(181, 12, 918, 695), layout.hole);
        assert_eq!(place(160, 0, 960, 720), layout.picture);
    }

    /// Square pixels (narrower than 4:3): the area is squeezed to the picture, which fills it,
    /// and the sides widen; past their stretch, black bars.
    #[test]
    fn the_area_is_squeezed_to_the_picture() {
        let layout = lay_out(&full_hd(), 1280, 720, Rim::Over, SQUARE).unwrap();
        assert_eq!(place(256, 0, 768, 720), layout.picture);
        assert_eq!(layout.picture, layout.area);
        assert_eq!((256, 0), (layout.left.width, layout.side_bar));
        // Around the picture with the overscan's 224 lines: the hole fits the picture, the
        // sides stretched within their limit.
        let overscan = Picture::filling(256.0 / 224.0);
        let layout = lay_out(&full_hd(), 1280, 720, Rim::Around, overscan).unwrap();
        assert_eq!(layout.hole.height, layout.picture.height);
        assert!(
            (layout.hole.width - layout.picture.width).abs() <= 1,
            "{layout:?}"
        );
        assert_eq!(0, layout.side_bar);
        // Far narrower than the squeeze allows: the area at 0.7, the picture centred in it.
        let narrow = lay_out(&full_hd(), 1280, 720, Rim::Over, Picture::filling(0.5)).unwrap();
        assert_eq!(672, narrow.area.width);
        assert_eq!(360, narrow.picture.width);
        assert_eq!(narrow.area.x + 156, narrow.picture.x);
    }

    /// Around the picture: the picture fills the hole's height, so the rim hides nothing of it
    /// where it is thinnest.
    #[test]
    fn around_the_picture_it_fits_the_hole() {
        let layout = lay_out(&full_hd(), 1920, 1080, Rim::Around, SQUARE).unwrap();
        assert_eq!((404, 18, 1111, 1042), (layout.hole.x, layout.hole.y, layout.hole.width, layout.hole.height));
        assert_eq!((18, 1042), (layout.picture.y, layout.picture.height));
        assert_eq!(1111, layout.picture.width);
        assert!(layout.picture.x >= layout.hole.x && layout.picture.right() <= layout.hole.right());
        // A 4:3 picture is as wide as the hole, within a pixel.
        let wide = lay_out(
            &full_hd(),
            1920,
            1080,
            Rim::Around,
            Picture::filling(4.0 / 3.0),
        )
        .unwrap();
        assert!(
            (wide.picture.width - wide.hole.width).abs() <= 13,
            "{wide:?}"
        );
    }

    /// 2160 x 1080: the sides stretched to the edges.
    #[test]
    fn a_wider_view_stretches_the_sides() {
        let layout = lay_out(&full_hd(), 2160, 1080, Rim::Over, FOUR_THREE).unwrap();
        assert_eq!(place(360, 0, 1440, 1080), layout.area);
        assert_eq!(place(0, 0, 360, 1080), layout.left);
        assert_eq!(0, layout.side_bar);
    }

    /// 32:9: the sides stretched as far as they go, black bars beyond.
    #[test]
    fn a_very_wide_view_has_bars() {
        let layout = lay_out(&full_hd(), 3840, 1080, Rim::Over, FOUR_THREE).unwrap();
        assert_eq!((432, 432), (layout.left.width, layout.right.width));
        assert_eq!(768, layout.side_bar);
        assert_eq!((768, 1200), (layout.left.x, layout.area.x));
        assert_eq!(3072, layout.right.right());
    }

    /// 16:10 keeps a bezel with narrower sides; 4:3 and portrait have none.
    #[test]
    fn a_narrower_view_shrinks_the_sides_then_drops_the_bezel() {
        let layout = lay_out(&full_hd(), 1680, 1050, Rim::Over, FOUR_THREE).unwrap();
        assert_eq!(1400, layout.area.width);
        assert_eq!(140, layout.left.width);
        assert_eq!(None, lay_out(&full_hd(), 1440, 1080, Rim::Over, FOUR_THREE));
        assert_eq!(None, lay_out(&full_hd(), 1080, 2340, Rim::Over, SQUARE));
        assert_eq!(None, lay_out(&full_hd(), 0, 0, Rim::Over, SQUARE));
    }

    /// An eye of Full SBS on a 1920 x 1080 window is 960 x 1080: no room for the sides.
    #[test]
    fn an_eye_of_full_sbs_is_laid_out_on_its_own() {
        assert_eq!(None, lay_out(&full_hd(), 960, 1080, Rim::Over, FOUR_THREE));
        // An eye of Half SBS is laid out at the window's size, then squeezed with its picture.
        assert!(lay_out(&full_hd(), 1920, 1080, Rim::Over, SQUARE).is_some());
    }

    /// Owner, 2026-11-28: the bezel is laid around the picture where it is without one; the
    /// picture, as high as a 1600 x 900 view in square pixels, keeps its place to the pixel.
    #[test]
    fn the_bezel_goes_around_the_picture_where_it_is() {
        let picture = Place {
            x: 286,
            y: 0,
            width: 1029,
            height: 900,
        };
        let wanted = Picture {
            aspect: 256.0 / 224.0,
            height: Some(900),
        };
        for rim in [Rim::Around, Rim::Over, Rim::Hidden] {
            let layout = lay_out(&full_hd(), 1600, 900, rim, wanted)
                .unwrap()
                .centred_on(picture, 900);
            let centre = |place: Place| (2 * place.x + place.width, 2 * place.y + place.height);
            let (x, y) = centre(layout.picture);
            let (want_x, want_y) = centre(picture);
            // Across to the pixel; down within one, the bezel kept over the whole height.
            assert!((x - want_x).abs() <= 1 && (y - want_y).abs() <= 2, "{rim:?} {layout:?}");
            assert!(layout.area.y <= 0 && layout.area.bottom() >= 900, "{rim:?} {layout:?}");
            assert_eq!(900, layout.picture.height);
        }
    }

    /// Owner, 2026-11-28: the bezel goes around the picture as large as it is on the screen. A
    /// smaller picture is wrapped, the whole bezel in the view; one as high as the view keeps
    /// the bezel the view's height, its rim over the picture's top and bottom rows; a larger one
    /// (a 3D camera drawn in) enlarges the bezel past the view. Across, the opening fits the
    /// picture.
    #[test]
    fn the_bezel_goes_around_the_picture_as_large_as_it_is() {
        let geometry = full_hd();
        let layout_of = |height: i32| {
            let picture = Picture {
                aspect: 256.0 / 240.0,
                height: Some(height),
            };
            lay_out(&geometry, 1920, 1080, Rim::Around, picture).unwrap()
        };
        let wrapped = layout_of(960);
        assert_eq!((42, 995), (wrapped.area.y, wrapped.area.height));
        assert_eq!(wrapped.hole.height, 960);
        let full = layout_of(1080);
        assert_eq!((0, 1080), (full.area.y, full.area.height));
        let drawn_in = layout_of(1440);
        assert_eq!(1440, drawn_in.picture.height);
        assert!(drawn_in.area.y < 0 && drawn_in.area.bottom() > 1080, "{drawn_in:?}");
        for layout in [wrapped, full, drawn_in] {
            assert!((layout.hole.width - layout.picture.width).abs() <= 1, "{layout:?}");
        }
        assert_eq!(Rim::Hidden, Rim::from_setting(2));
    }
}
