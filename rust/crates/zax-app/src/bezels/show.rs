//! The bezel of the game in play, frame after frame (lot BEZELS).
//!
//! [`BezelShow::update`] is told each frame which bezel is wanted and for what view; it asks the
//! [`Downloader`] for its file, decodes it, and composes the picture the interface shows, the
//! bezel at the exact size of its layout (each side and the 4:3 area resampled to their own
//! widths), on threads of their own: nothing is done again while the layout stays the same
//! (owner request: not redrawn for nothing), and the bezel of the previous size stays shown
//! while the new one is made. It gives back where the picture goes, for the head-on view, and
//! what the interface draws.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;

use zax_platform::ui_image::{PictureUpdate, UiPicture, FIRST_PICTURE_ID};
use zax_render::assets::ImageData;
use zax_render::camera::PictureFrame;

use super::geometry::{self, Geometry};
use super::layout::{self, Layout, Picture, Rim};
use super::{Bezel, BezelState, Downloader};

/// The texture id of the bezel in the interface (the save state thumbnail is the first one).
pub const BEZEL_PICTURE_ID: usize = FIRST_PICTURE_ID + 1;

/// What is wanted this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wanted {
    /// The game's bezel.
    pub bezel: Bezel,
    /// Where its rim goes.
    pub rim: Rim,
    /// The size of the view the picture is drawn in (an eye's in side-by-side).
    pub view: (i32, i32),
    /// The head-on picture's aspect (what the overscan leaves of it).
    pub picture_aspect: f32,
    /// Lot SCALING: the picture's rows when it is scaled by a whole multiple of them, which is
    /// then the largest the bezel lets it be in the view; `None` fills the hole.
    pub integer_rows: Option<i32>,
}

/// What the interface draws this frame: the bezel's layout in the view, and whether its picture
/// is there to be drawn (it is not until the first one is made).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    /// Where everything goes, in pixels of the view.
    pub layout: Layout,
}

/// A decoded bezel.
struct Source {
    bezel: Bezel,
    image: Arc<ImageData>,
    without_rim: Arc<ImageData>,
    geometry: Geometry,
}

/// What a composed picture is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    bezel: Bezel,
    hidden_rim: bool,
    layout: Layout,
}

/// The bezel of the game in play.
#[derive(Default)]
pub struct BezelShow {
    source: Option<Source>,
    loading: Option<(Bezel, Receiver<Option<Source>>)>,
    /// The bezel the interface has a picture of, and the layout it was made for.
    texture: Option<Key>,
    building: Option<(Key, Receiver<Option<UiPicture>>)>,
    updates: Vec<PictureUpdate>,
}

impl BezelShow {
    /// The changes of the interface's pictures since the last call.
    pub fn take_picture_updates(&mut self) -> Vec<PictureUpdate> {
        std::mem::take(&mut self.updates)
    }

    /// This frame: the bezel `wanted` (none when no bezel is to be shown), its file asked of
    /// `downloader`. Gives where the head-on picture goes and what the interface draws, once the
    /// bezel's picture is there.
    pub fn update(
        &mut self,
        wanted: Option<Wanted>,
        downloader: &mut Downloader,
    ) -> Option<(PictureFrame, Shown)> {
        let Some(wanted) = wanted else {
            self.forget_texture();
            return None;
        };
        self.load(wanted.bezel, downloader);
        let source = self
            .source
            .as_ref()
            .filter(|source| source.bezel == wanted.bezel)?;
        let layout = layout::lay_out(
            &source.geometry,
            wanted.view.0,
            wanted.view.1,
            wanted.rim,
            picture_of(&source.geometry, &wanted),
        );
        let Some(layout) = layout else {
            self.forget_texture();
            return None;
        };
        let key = Key {
            bezel: wanted.bezel,
            hidden_rim: wanted.rim == Rim::Hidden,
            layout,
        };
        self.build(key);
        // The picture of another size of the same bezel and rim stays shown, stretched, while
        // the new one is made.
        self.texture
            .filter(|texture| texture.bezel == key.bezel && texture.hidden_rim == key.hidden_rim)?;
        Some((picture_frame(&layout, wanted.view), Shown { layout }))
    }

    /// Asks for `bezel`'s file and decodes it once it is there.
    fn load(&mut self, bezel: Bezel, downloader: &Downloader) {
        if self
            .source
            .as_ref()
            .is_some_and(|source| source.bezel == bezel)
        {
            return;
        }
        if let Some((loading, receiver)) = &self.loading {
            if *loading == bezel {
                // Otherwise still being read, or unreadable: nothing to show this run.
                if let Ok(Some(source)) = receiver.try_recv() {
                    self.source = Some(source);
                    self.loading = None;
                }
                return;
            }
        }
        let BezelState::Ready(path) = downloader.request(bezel) else {
            return;
        };
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let source = std::fs::read(&path)
                .ok()
                .and_then(|file| zax_render::assets::png_image::decode(&file).ok())
                .and_then(|image| {
                    let geometry = Geometry::measure(&image)?;
                    let without_rim = Arc::new(geometry::without_rim(&image));
                    Some(Source {
                        bezel,
                        image: Arc::new(image),
                        without_rim,
                        geometry,
                    })
                });
            let _ = sender.send(source);
        });
        self.loading = Some((bezel, receiver));
    }

    /// Makes the picture of `key` unless it is there or being made; hands a finished one to the
    /// interface.
    fn build(&mut self, key: Key) {
        if let Some((building, receiver)) = &self.building {
            match receiver.try_recv() {
                Ok(picture) => {
                    let made = *building;
                    self.building = None;
                    if let Some(picture) = picture {
                        self.updates.push(PictureUpdate {
                            id: BEZEL_PICTURE_ID,
                            picture: Some(picture),
                        });
                        self.texture = Some(made);
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.building = None,
            }
        }
        if self.texture == Some(key) || self.building.is_some() {
            return;
        }
        let Some(source) = self
            .source
            .as_ref()
            .filter(|source| source.bezel == key.bezel)
        else {
            return;
        };
        let image = if key.hidden_rim {
            Arc::clone(&source.without_rim)
        } else {
            Arc::clone(&source.image)
        };
        let geometry = source.geometry;
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(compose(&image, &geometry, &key.layout));
        });
        self.building = Some((key, receiver));
    }

    /// No bezel shown: the interface drops its picture.
    fn forget_texture(&mut self) {
        if self.texture.take().is_some() {
            self.updates.push(PictureUpdate {
                id: BEZEL_PICTURE_ID,
                picture: None,
            });
        }
    }
}

/// Lot SCALING: the picture `wanted` asks for in `geometry`'s bezel: filling the hole, or a
/// whole multiple of its rows, the largest the bezel lets it be.
fn picture_of(geometry: &Geometry, wanted: &Wanted) -> Picture {
    match wanted.integer_rows.filter(|rows| *rows > 0) {
        Some(rows) => {
            let room = layout::largest_picture_height(geometry, wanted.view.1, wanted.rim);
            Picture {
                aspect: wanted.picture_aspect,
                height: Some(crate::picture_scaling::multiple(room, rows) * rows),
            }
        }
        None => Picture::filling(wanted.picture_aspect),
    }
}

/// Where the head-on picture goes for `layout` in a view of `view`.
#[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
fn picture_frame(layout: &Layout, (width, height): (i32, i32)) -> PictureFrame {
    let height = height.max(1) as f32;
    let picture = layout.picture;
    let centre_x = picture.x as f32 + picture.width as f32 / 2.0;
    let centre_y = picture.y as f32 + picture.height as f32 / 2.0;
    PictureFrame {
        height: picture.height as f32 / height,
        offset: [
            (centre_x - width as f32 / 2.0) / height,
            (centre_y - height / 2.0) / height,
        ],
    }
}

/// The bezel `image` (of `geometry`) at the size of `layout`: its left side, its 4:3 area and its
/// right side each resampled to their widths, the whole to the bezel's height.
fn compose(image: &ImageData, geometry: &Geometry, layout: &Layout) -> Option<UiPicture> {
    let bezel = layout.bezel();
    let (width, height) = (
        usize::try_from(bezel.width).ok()?,
        usize::try_from(bezel.height).ok()?,
    );
    if width == 0 || height == 0 {
        return None;
    }
    let area = geometry.picture;
    let parts = [
        (0, area.x, layout.left.width),
        (area.x, area.width, layout.area.width),
        (area.right(), image.width - area.right(), layout.right.width),
    ];
    let premultiplied = premultiply(image);
    let mut out = vec![0.0f32; width * height * 4];
    let mut x = 0;
    for (from, columns, to) in parts {
        let to = usize::try_from(to).ok()?;
        if columns == 0 || to == 0 {
            continue;
        }
        let part = resample(
            &premultiplied,
            image.width,
            (from, columns),
            image.height,
            (to.min(width - x), height),
        );
        for row in 0..height {
            let to_width = to.min(width - x);
            let target = (row * width + x) * 4;
            out[target..target + to_width * 4]
                .copy_from_slice(&part[row * to_width * 4..(row + 1) * to_width * 4]);
        }
        x += to;
        if x >= width {
            break;
        }
    }
    Some(UiPicture {
        width: u32::try_from(width).ok()?,
        height: u32::try_from(height).ok()?,
        rgba: unpremultiply(&out),
    })
}

/// `image`'s pixels as premultiplied floats (filtering straight alpha bleeds the colour of the
/// transparent pixels into the edges).
fn premultiply(image: &ImageData) -> Vec<f32> {
    image
        .pixels
        .chunks_exact(4)
        .flat_map(|pixel| {
            let alpha = f32::from(pixel[3]) / 255.0;
            [
                f32::from(pixel[0]) * alpha,
                f32::from(pixel[1]) * alpha,
                f32::from(pixel[2]) * alpha,
                f32::from(pixel[3]),
            ]
        })
        .collect()
}

/// Premultiplied floats back to RGBA bytes.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to 0..=255.
fn unpremultiply(pixels: &[f32]) -> Vec<u8> {
    pixels
        .chunks_exact(4)
        .flat_map(|pixel| {
            let alpha = pixel[3].clamp(0.0, 255.0);
            let colour = |value: f32| {
                if alpha <= 0.0 {
                    0
                } else {
                    (value * 255.0 / alpha).round().clamp(0.0, 255.0) as u8
                }
            };
            [
                colour(pixel[0]),
                colour(pixel[1]),
                colour(pixel[2]),
                alpha.round() as u8,
            ]
        })
        .collect()
}

/// The columns `from` to `from + columns` of the `width` x `height` premultiplied picture
/// `pixels`, resampled to `to.0` x `to.1`: averaged over what each target pixel covers when it
/// shrinks, interpolated when it grows.
fn resample(
    pixels: &[f32],
    width: usize,
    (from, columns): (usize, usize),
    height: usize,
    (to_width, to_height): (usize, usize),
) -> Vec<f32> {
    // Across, then down.
    let across = resample_axis(
        |x, y| &pixels[(y * width + from + x) * 4..(y * width + from + x) * 4 + 4],
        columns,
        height,
        to_width,
        true,
    );
    resample_axis(
        |x, y| &across[(y * to_width + x) * 4..(y * to_width + x) * 4 + 4],
        height,
        to_width,
        to_height,
        false,
    )
}

/// One axis of [`resample`]: `count` source pixels along it (`horizontal` or not), `lines`
/// across it, to `to` pixels along it.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn resample_axis<'a>(
    source: impl Fn(usize, usize) -> &'a [f32],
    count: usize,
    lines: usize,
    to: usize,
    horizontal: bool,
) -> Vec<f32> {
    let scale = count as f32 / to as f32;
    let mut out = vec![0.0f32; to * lines * 4];
    for line in 0..lines {
        for target in 0..to {
            let mut sum = [0.0f32; 4];
            if scale > 1.0 {
                // Shrinking: the average of the source pixels the target covers, weighted.
                let start = target as f32 * scale;
                let end = start + scale;
                let mut at = start.floor() as usize;
                let mut weight_total = 0.0;
                while (at as f32) < end && at < count {
                    let weight = (end.min(at as f32 + 1.0) - start.max(at as f32)).max(0.0);
                    let pixel = if horizontal {
                        source(at, line)
                    } else {
                        source(line, at)
                    };
                    for channel in 0..4 {
                        sum[channel] += pixel[channel] * weight;
                    }
                    weight_total += weight;
                    at += 1;
                }
                if weight_total > 0.0 {
                    for value in &mut sum {
                        *value /= weight_total;
                    }
                }
            } else {
                // Growing (or the same size): between the two nearest source pixels.
                let position = ((target as f32 + 0.5) * scale - 0.5).max(0.0);
                let left = (position.floor() as usize).min(count - 1);
                let right = (left + 1).min(count - 1);
                let fraction = position - left as f32;
                let (a, b) = if horizontal {
                    (source(left, line), source(right, line))
                } else {
                    (source(line, left), source(line, right))
                };
                for channel in 0..4 {
                    sum[channel] = a[channel] + (b[channel] - a[channel]) * fraction;
                }
            }
            let index = if horizontal {
                (line * to + target) * 4
            } else {
                (target * lines + line) * 4
            };
            out[index..index + 4].copy_from_slice(&sum);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bezels::geometry::Rect;

    /// A 16 x 9 bezel: red sides, a transparent 4:3 area (x 2 to 13) but for a white rim of one
    /// pixel.
    fn bezel() -> (ImageData, Geometry) {
        let (width, height) = (16, 9);
        let mut pixels = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let inside = (2..14).contains(&x);
                let hole = (3..13).contains(&x) && (1..8).contains(&y);
                pixels.extend_from_slice(match (inside, hole) {
                    (false, _) => &[255, 0, 0, 255],
                    (true, false) => &[255, 255, 255, 255],
                    (true, true) => &[9, 9, 9, 0],
                });
            }
        }
        let image = ImageData {
            width,
            height,
            pixels,
        };
        let geometry = Geometry::measure(&image).unwrap();
        (image, geometry)
    }

    #[test]
    fn the_picture_is_composed_at_the_layout_size() {
        let (image, geometry) = bezel();
        assert_eq!(
            Rect {
                x: 3,
                y: 1,
                width: 10,
                height: 7
            },
            geometry.hole
        );
        // Twice the size: the sides stretched as far as they go, black bars beyond.
        let layout =
            layout::lay_out(&geometry, 40, 18, Rim::Over, Picture::filling(4.0 / 3.0)).unwrap();
        assert_eq!((6, 2), (layout.left.width, layout.side_bar));
        let picture = compose(&image, &geometry, &layout).unwrap();
        assert_eq!((36, 18), (picture.width, picture.height));
        assert!(picture.is_whole());
        let at = |x: u32, y: u32| {
            let index = ((y * picture.width + x) * 4) as usize;
            &picture.rgba[index..index + 4]
        };
        assert_eq!(&[255, 0, 0, 255], at(0, 9));
        assert_eq!(&[255, 0, 0, 255], at(35, 9));
        // The middle of the hole stays transparent, its colour not bled from the sides.
        assert_eq!(0, at(18, 9)[3]);
        // The rim is opaque at the area's edge.
        assert_eq!(
            255,
            at(u32::try_from(layout.area.x - layout.side_bar).unwrap(), 0)[3]
        );
    }

    #[test]
    fn the_frame_says_where_the_picture_goes() {
        let (_, geometry) = bezel();
        let layout =
            layout::lay_out(&geometry, 32, 18, Rim::Around, Picture::filling(1.0)).unwrap();
        let frame = picture_frame(&layout, (32, 18));
        assert!((frame.height - 14.0 / 18.0).abs() < 0.001, "{frame:?}");
        assert!(
            frame.offset[0].abs() < 0.05 && frame.offset[1].abs() < 0.05,
            "{frame:?}"
        );
    }

    /// A bezel on disk is decoded, its picture made, and only then shown; nothing is wanted, the
    /// interface drops it.
    #[test]
    fn a_bezel_shows_once_its_picture_is_made() {
        let root = std::env::temp_dir().join(format!("zaxnes-bezel-show-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let smb = Bezel {
            folder: "NES",
            name: "Super Mario Bros. (World)",
        };
        let (image, _) = bezel();
        let png = zax_render::assets::png_image::encode_rgba(16, 9, &image.pixels).unwrap();
        std::fs::create_dir_all(smb.file(&root).parent().unwrap()).unwrap();
        std::fs::write(smb.file(&root), png).unwrap();
        let mut show = BezelShow::default();
        let mut downloader = Downloader::new(
            Arc::new(zax_achievements::UreqTransport::new()),
            root.clone(),
        );
        let wanted = Wanted {
            bezel: smb,
            rim: Rim::Around,
            view: (32, 18),
            picture_aspect: 10.0 / 7.0,
            integer_rows: None,
        };
        let mut shown = None;
        for _ in 0..500 {
            shown = show.update(Some(wanted), &mut downloader);
            if shown.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(shown.is_some());
        let updates = show.take_picture_updates();
        assert_eq!(1, updates.len());
        assert_eq!(BEZEL_PICTURE_ID, updates[0].id);
        assert_eq!(
            Some((32, 18)),
            updates[0].picture.as_ref().map(|p| (p.width, p.height))
        );
        // The same layout: nothing made again.
        assert!(show.update(Some(wanted), &mut downloader).is_some());
        assert_eq!(Vec::<PictureUpdate>::new(), show.take_picture_updates());
        assert_eq!(None, show.update(None, &mut downloader));
        assert_eq!(
            vec![PictureUpdate {
                id: BEZEL_PICTURE_ID,
                picture: None
            }],
            show.take_picture_updates()
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
