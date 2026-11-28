//! How the head-on 2D picture is scaled to the view (Rust-only, lot SCALING, owner request of
//! 2026-11-27): `video.scaling` and `video.scaling_fill_height`.
//!
//! - **Default** (owner's choice of 2026-11-28): the picture fills the height, the rows enlarged
//!   nearest by a whole factor (at most 3) then blended, the columns blended: sharp lines, soft
//!   columns.
//! - **Sharp**: the picture fills the view's height; inside a screen pixel that
//!   straddles two console pixels the two are blended, nowhere else (sharp-bilinear, in the scene
//!   shader).
//! - **Integer vertical**: each console row is a whole number of screen rows; the width follows
//!   the pixel aspect, the columns read nearest (some a screen pixel wider than others).
//! - **Integer strict**: whole numbers across too; the pixel aspect is the nearest ratio of two
//!   whole numbers.
//! - **Nearest** and **Bilinear**: the picture fills the height, read nearest or blended.
//!
//! In the integer modes `video.scaling_fill_height` cuts a few more rows (at most
//! [`MAX_FILL_ROWS`] on each side) when the next multiple then fills the height better; the
//! overscan's own values are left as they are.

use zax_render::camera::PictureFrame;

/// The most rows the fill cuts on each side, above the overscan's.
pub const MAX_FILL_ROWS: i32 = 12;

/// What `video.scaling` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scaling {
    /// Fill the height, sharp rows and soft columns.
    SoftColumns,
    /// Fill the height, the Robidoux Soft cubic (owner request, 2026-11-28).
    Robidoux,
    /// Fill the height, sharp-bilinear (the default).
    Sharp,
    /// Whole screen rows per console row.
    IntegerVertical,
    /// Whole screen rows and columns per console pixel.
    IntegerStrict,
    /// Fill the height, nearest.
    Nearest,
    /// Fill the height, bilinear.
    Bilinear,
}

impl Scaling {
    /// The mode `video.scaling` holds (the default for an unknown value).
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            1 => Self::Sharp,
            2 => Self::IntegerVertical,
            3 => Self::IntegerStrict,
            4 => Self::Nearest,
            5 => Self::Bilinear,
            0 => Self::SoftColumns,
            6 => Self::Robidoux,
            _ => Self::Sharp,
        }
    }

    /// Whether the picture's height is a whole multiple of its rows.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        matches!(self, Self::IntegerVertical | Self::IntegerStrict)
    }

    /// How the picture texture is read: `zax_render::scene::PICTURE_NEAREST`, `_SHARP` or
    /// `_BILINEAR`.
    #[must_use]
    pub const fn filter(self) -> i32 {
        match self {
            Self::SoftColumns => zax_render::scene::PICTURE_SOFT_COLUMNS,
            Self::Robidoux => zax_render::scene::PICTURE_ROBIDOUX,
            Self::Sharp => zax_render::scene::PICTURE_SHARP,
            Self::Bilinear => zax_render::scene::PICTURE_BILINEAR,
            Self::IntegerVertical | Self::IntegerStrict | Self::Nearest => {
                zax_render::scene::PICTURE_NEAREST
            }
        }
    }
}

/// The largest whole multiple of `rows` that fits in `height` screen rows, at least 1.
#[must_use]
pub fn multiple(height: i32, rows: i32) -> i32 {
    if rows <= 0 {
        return 1;
    }
    (height / rows).max(1)
}

/// The rows to cut on each side, besides the overscan's, so that the next multiple of the
/// remaining rows fits the height: 0 when that would cut more than [`MAX_FILL_ROWS`] a side.
/// 224 rows on 1080: ×4 leaves 184 rows of black; 216 rows at ×5 fill it, 4 more cut a side.
#[must_use]
pub fn fill_rows(height: i32, rows: i32) -> i32 {
    if rows <= 0 || height <= 0 {
        return 0;
    }
    let next = multiple(height, rows) + 1;
    let fits = height / next;
    let cut = (rows - fits + 1) / 2;
    if fits <= 0 || cut > MAX_FILL_ROWS {
        0
    } else {
        cut.max(0)
    }
}

/// The pixel aspect integer strict scaling gives `aspect` at a vertical multiple of `multiple`:
/// the nearest whole number of columns per console pixel over `multiple`.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // Small multiples.
pub fn strict_aspect(aspect: f32, multiple: i32) -> f32 {
    let multiple = multiple.max(1);
    let columns = (aspect * multiple as f32).round().max(1.0);
    columns / multiple as f32
}

/// Where the picture goes when it is `picture_height` screen rows high in a view of `view`,
/// centred on whole screen pixels so that each console row starts on a screen row (and, with
/// a `picture_width` of whole columns, each column on a screen column).
#[must_use]
#[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
pub fn frame(view: (i32, i32), picture_width: i32, picture_height: i32) -> PictureFrame {
    let (width, height) = (view.0.max(1), view.1.max(1));
    let top = (height - picture_height) / 2;
    let left = (width - picture_width) / 2;
    let centre_x = left as f32 + picture_width as f32 / 2.0;
    let centre_y = top as f32 + picture_height as f32 / 2.0;
    let height = height as f32;
    PictureFrame {
        height: picture_height as f32 / height,
        offset: [
            (centre_x - width as f32 / 2.0) / height,
            (centre_y - height / 2.0) / height,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_multiple_is_the_largest_that_fits() {
        assert_eq!(4, multiple(1080, 240));
        assert_eq!(4, multiple(1080, 224));
        assert_eq!(6, multiple(1440, 240));
        assert_eq!(1, multiple(100, 240), "never below 1");
    }

    #[test]
    fn the_fill_cuts_a_few_rows_for_the_next_multiple() {
        // 224 on 1080: 216 rows at ×5, 4 more a side.
        assert_eq!(4, fill_rows(1080, 224));
        // 240 on 1080: 216 at ×5, 12 a side, the most allowed.
        assert_eq!(12, fill_rows(1080, 240));
        // 240 on 720: ×4 needs 180 rows, 30 a side: too many.
        assert_eq!(0, fill_rows(720, 240));
        // 240 on 1440 is ×6 exactly: the next (×7) would cut 18 a side.
        assert_eq!(0, fill_rows(1440, 240));
    }

    #[test]
    fn strict_scaling_takes_whole_columns() {
        // 8:7 at ×4: 4.57 columns, 5 taken (5:4); at ×7: 8 exactly.
        assert!((strict_aspect(8.0 / 7.0, 4) - 1.25).abs() < 1e-6);
        assert!((strict_aspect(8.0 / 7.0, 7) - 8.0 / 7.0).abs() < 1e-6);
        assert!((strict_aspect(1.0, 4) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_frame_lands_on_whole_pixels() {
        // 960 rows in 1080: 60 above, centred.
        let frame = frame((1920, 1080), 1170, 960);
        assert!((frame.height - 960.0 / 1080.0).abs() < 1e-6);
        assert!(frame.offset[1].abs() < 1e-6);
        // An odd room keeps the top on a whole row: 1079 - 960 = 119, 59 above.
        let frame = super::frame((1920, 1079), 1170, 960);
        let top = (1079.0 / 2.0 + frame.offset[1] * 1079.0) - 480.0;
        assert!((top - 59.0).abs() < 1e-3, "{top}");
    }

    #[test]
    fn the_filters_follow_the_mode() {
        assert_eq!(zax_render::scene::PICTURE_SHARP, Scaling::Sharp.filter());
        assert_eq!(
            zax_render::scene::PICTURE_SOFT_COLUMNS,
            Scaling::from_setting(0).filter()
        );
        assert_eq!(
            zax_render::scene::PICTURE_NEAREST,
            Scaling::IntegerVertical.filter()
        );
        assert!(Scaling::from_setting(2).is_integer());
        assert!(Scaling::from_setting(3).is_integer());
        assert!(!Scaling::from_setting(7).is_integer());
    }
}
