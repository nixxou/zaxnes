//! Where the picture goes in a bezel, read from its transparency (lot BEZELS).
//!
//! The project's bezels are made for RetroArch, which draws the overlay over the whole screen and
//! the game's 4:3 picture over the whole height, centred: on a 1920 x 1080 bezel, x 240 to 1679.
//! Their `.cfg` files give no geometry. Inside that 4:3 area the bezel leaves a hole, fully
//! transparent, and between the hole and the area's edges draws a rim over the picture: a few
//! opaque pixels, then a gradient getting clearer towards the hole, rounded at the corners.
//! [`Geometry::measure`] reads the area, the hole and the rim of one bezel; [`without_rim`] takes
//! the rim off (the option "bezel rim over the picture" off).

use zax_render::assets::ImageData;

/// The alpha from which a pixel of the rim counts as opaque (the project's bezels hold 254s in
/// their opaque parts).
pub const OPAQUE: u8 = 250;

/// A rectangle of pixels: `x` to `x + width - 1`, `y` to `y + height - 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Its left column.
    pub x: usize,
    /// Its top row.
    pub y: usize,
    /// Its width.
    pub width: usize,
    /// Its height.
    pub height: usize,
}

impl Rect {
    /// The column just right of it.
    #[must_use]
    pub const fn right(&self) -> usize {
        self.x + self.width
    }

    /// The row just under it.
    #[must_use]
    pub const fn bottom(&self) -> usize {
        self.y + self.height
    }
}

/// The picture's place in one bezel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    /// The size of the bezel.
    pub width: usize,
    /// Its height.
    pub height: usize,
    /// The 4:3 area the picture fills, the whole height, centred (RetroArch's).
    pub picture: Rect,
    /// The fully transparent part of it: the smallest rectangle holding every transparent pixel
    /// of the area. The rim lies between it and the area's edges.
    pub hole: Rect,
    /// Where the rim stops being opaque: the smallest rectangle holding every pixel of the area
    /// less than [`OPAQUE`]. The rim's inner edge is curved and its last pixels a gradient: the
    /// picture fills this rectangle (owner, 2026-11-28), under the gradient, so that no gap shows
    /// between the rim and the picture where the rim is thinnest.
    pub opening: Rect,
    /// The pixels of the area the bezel draws on (not fully transparent), the rim.
    pub rim_pixels: usize,
    /// The pixels of the hole's rectangle that are not fully transparent: its rounded corners.
    pub rim_in_hole: usize,
    /// The pixels outside the area that are not fully opaque (the sides should be).
    pub clear_outside: usize,
}

impl Geometry {
    /// The geometry of `image`, `None` when its 4:3 area has no transparent pixel (not a bezel).
    #[must_use]
    pub fn measure(image: &ImageData) -> Option<Self> {
        let (width, height) = (image.width, image.height);
        let picture = picture_area(width, height);
        let alpha = |x: usize, y: usize| image.pixels[(y * width + x) * 4 + 3];
        let (mut left, mut top, mut right, mut bottom) = (usize::MAX, usize::MAX, 0, 0);
        let mut open = (usize::MAX, usize::MAX, 0, 0);
        let mut rim_pixels = 0;
        let mut clear_outside = 0;
        for y in 0..height {
            for x in 0..width {
                let value = alpha(x, y);
                if x < picture.x || x >= picture.right() {
                    clear_outside += usize::from(value < 255);
                    continue;
                }
                if value < OPAQUE {
                    open = (open.0.min(x), open.1.min(y), open.2.max(x), open.3.max(y));
                }
                if value == 0 {
                    left = left.min(x);
                    right = right.max(x);
                    top = top.min(y);
                    bottom = bottom.max(y);
                } else {
                    rim_pixels += 1;
                }
            }
        }
        if left == usize::MAX {
            return None;
        }
        let hole = Rect {
            x: left,
            y: top,
            width: right - left + 1,
            height: bottom - top + 1,
        };
        let opening = Rect {
            x: open.0,
            y: open.1,
            width: open.2 - open.0 + 1,
            height: open.3 - open.1 + 1,
        };
        let mut rim_in_hole = 0;
        for y in hole.y..hole.bottom() {
            for x in hole.x..hole.right() {
                rim_in_hole += usize::from(alpha(x, y) != 0);
            }
        }
        Some(Self {
            width,
            height,
            picture,
            hole,
            opening,
            rim_pixels,
            rim_in_hole,
            clear_outside,
        })
    }

    /// How deep the rim goes into the picture on each side, in pixels of the bezel: left, top,
    /// right, bottom.
    #[must_use]
    pub const fn rim(&self) -> [usize; 4] {
        [
            self.hole.x - self.picture.x,
            self.hole.y - self.picture.y,
            self.picture.right() - self.hole.right(),
            self.picture.bottom() - self.hole.bottom(),
        ]
    }
}

/// The 4:3 area of a bezel of `width` x `height`: the whole height, centred.
#[must_use]
pub fn picture_area(width: usize, height: usize) -> Rect {
    let picture_width = (height * 4 / 3).min(width);
    Rect {
        x: (width - picture_width) / 2,
        y: 0,
        width: picture_width,
        height,
    }
}

/// `image` without its rim: its 4:3 area made fully transparent, so the whole picture shows.
#[must_use]
pub fn without_rim(image: &ImageData) -> ImageData {
    let mut cleared = image.clone();
    let area = picture_area(image.width, image.height);
    for y in area.y..area.bottom() {
        let row = y * image.width * 4;
        for x in area.x..area.right() {
            cleared.pixels[row + x * 4 + 3] = 0;
        }
    }
    cleared
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 16 x 9 bezel: its 4:3 area x 2 to 13, a hole x 4 to 11 and y 1 to 7, a corner of the
    /// hole drawn on.
    fn bezel() -> ImageData {
        let (width, height) = (16, 9);
        let mut pixels = vec![255u8; width * height * 4];
        for y in 1..8 {
            for x in 4..12 {
                pixels[(y * width + x) * 4 + 3] = 0;
            }
        }
        pixels[(width + 4) * 4 + 3] = 90;
        ImageData {
            width,
            height,
            pixels,
        }
    }

    #[test]
    fn the_area_the_hole_and_the_rim() {
        let geometry = Geometry::measure(&bezel()).unwrap();
        assert_eq!(
            Rect {
                x: 2,
                y: 0,
                width: 12,
                height: 9
            },
            geometry.picture
        );
        assert_eq!(
            Rect {
                x: 4,
                y: 1,
                width: 8,
                height: 7
            },
            geometry.hole
        );
        assert_eq!([2, 1, 2, 1], geometry.rim());
        assert_eq!(12 * 9 - 8 * 7 + 1, geometry.rim_pixels);
        assert_eq!(1, geometry.rim_in_hole);
        assert_eq!(0, geometry.clear_outside);
        // RetroArch's area on a full HD bezel.
        assert_eq!(
            Rect {
                x: 240,
                y: 0,
                width: 1440,
                height: 1080
            },
            picture_area(1920, 1080)
        );
    }

    #[test]
    fn a_picture_without_a_hole_is_no_bezel() {
        let mut image = bezel();
        image.pixels.iter_mut().for_each(|byte| *byte = 255);
        assert_eq!(None, Geometry::measure(&image));
    }

    #[test]
    fn without_its_rim_the_whole_area_is_clear() {
        let cleared = without_rim(&bezel());
        let geometry = Geometry::measure(&cleared).unwrap();
        assert_eq!(geometry.picture, geometry.hole);
        assert_eq!([0, 0, 0, 0], geometry.rim());
        assert_eq!(0, geometry.rim_pixels);
        // The sides are left as they were.
        assert_eq!(255, cleared.pixels[3]);
    }
}

/// The geometry of every bezel of a copy of the project, grouped: how many share each one, and
/// those that stand out. `ZAXNES_BEZELS=<folder holding NES and Famicom> cargo test -p zax-app
/// --lib -- --ignored --nocapture the_geometry_of_every_bezel`.
#[cfg(test)]
#[test]
#[ignore = "needs ZAXNES_BEZELS, a copy of the project's NES and Famicom folders"]
fn the_geometry_of_every_bezel() {
    use std::collections::BTreeMap;
    let root =
        std::path::PathBuf::from(std::env::var_os("ZAXNES_BEZELS").expect("set ZAXNES_BEZELS"));
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for folder in ["NES", "Famicom"] {
        let mut files: Vec<_> = std::fs::read_dir(root.join(folder))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
            .collect();
        files.sort();
        for path in files {
            let name = format!("{folder}/{}", path.file_stem().unwrap().to_string_lossy());
            let key = match zax_render::assets::png_image::decode(&std::fs::read(&path).unwrap()) {
                Err(error) => format!("unreadable: {error}"),
                Ok(image) => match Geometry::measure(&image) {
                    None => format!("{}x{} no hole", image.width, image.height),
                    Some(g) => format!(
                        "{}x{} hole {},{} {}x{} rim {:?} corners {} clear-outside {}",
                        g.width,
                        g.height,
                        g.hole.x,
                        g.hole.y,
                        g.hole.width,
                        g.hole.height,
                        g.rim(),
                        g.rim_in_hole / 100 * 100,
                        if g.clear_outside == 0 {
                            "0".to_owned()
                        } else {
                            format!(">0 ({})", g.clear_outside / 1000 * 1000)
                        }
                    ),
                },
            };
            groups.entry(key).or_default().push(name);
        }
    }
    let mut sorted: Vec<_> = groups.into_iter().collect();
    sorted.sort_by_key(|(_, names)| std::cmp::Reverse(names.len()));
    for (key, names) in &sorted {
        println!("{:5} {key}  e.g. {}", names.len(), names[0]);
    }
}
