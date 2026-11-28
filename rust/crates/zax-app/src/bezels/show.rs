//! The bezel of the game in play, frame after frame (lot BEZELS).
//!
//! [`BezelShow::update`] is told each frame which bezel is wanted and for what view; it asks the
//! [`Downloader`] for its file, decodes it, and composes the picture the interface shows, the
//! bezel at the exact size of its layout (each side and the 4:3 area resampled to their own
//! widths), on threads of their own: nothing is done again while the layout stays the same
//! (owner request: not redrawn for nothing), and the bezel of the previous size stays shown
//! while the new one is made. It gives back what the interface draws: the bezel laid around the
//! picture where it already is, which it never moves (owner, 2026-11-28).

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;

use zax_platform::ui_image::{PictureUpdate, UiPicture, FIRST_PICTURE_ID};
use zax_render::assets::ImageData;
use zax_render::numerics::{Matrix4x4, Vector3};

use super::geometry::{self, Geometry};
use super::layout::{self, Layout, Picture, Place, Rim};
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
    /// Where the head-on picture is in the view without a bezel (owner, 2026-11-28: the bezel
    /// never moves nor resizes the picture; it is laid around it, in 2D as in 3D, whatever the
    /// camera does).
    pub picture: Place,
    /// Owner request, 2026-11-28 (in 2D, not in 3D): the bezel drawn in the picture's plane,
    /// moved with the camera; `None` keeps it fixed on the screen.
    pub follow: Option<Follow>,
}

/// The camera a bezel that follows it is drawn through: the frame's view-projection and the
/// picture's corners in the scene (left-bottom, right-bottom, left-top, right-top), which the
/// layout's picture stands for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Follow {
    /// The frame's view-projection matrix (row vectors, OpenGL clip space).
    pub view_projection: Matrix4x4,
    /// The picture's corners in the scene.
    pub corners: [Vector3; 4],
}

/// What the interface draws this frame: the bezel's layout in the view, and whether its picture
/// is there to be drawn (it is not until the first one is made).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// Where everything goes, in pixels of the view, the bezel fixed on the screen.
    pub layout: Layout,
    /// The camera it follows, if it does.
    pub follow: Option<Follow>,
    /// Where the picture is without a bezel, which the picture's corners in the scene stand for
    /// (the layout may have been moved a pixel off it to keep the view covered).
    pub picture: Place,
}

impl Shown {
    /// Where the point `(x, y)` of the fixed layout (pixels of a view of `view`) is drawn: the
    /// same point with a fixed bezel; with one that follows the camera, the point of the
    /// picture's plane it stands for, seen through the camera. `None` behind the camera.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
    pub fn point(&self, x: f32, y: f32, view: (i32, i32)) -> Option<[f32; 2]> {
        let Some(follow) = self.follow else {
            return Some([x, y]);
        };
        let picture = self.picture;
        let u = (x - picture.x as f32) / picture.width.max(1) as f32;
        let v = (y - picture.y as f32) / picture.height.max(1) as f32;
        let [left_bottom, right_bottom, left_top, _] = follow.corners;
        let at = left_bottom
            + (right_bottom - left_bottom) * u
            + (left_top - left_bottom) * (1.0 - v);
        project(&follow.view_projection, at, view)
    }
}

/// Where the scene point `at` is seen through `view_projection` in a view of `view`, in its
/// pixels; `None` behind the camera.
#[must_use]
#[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
pub fn project(view_projection: &Matrix4x4, at: Vector3, view: (i32, i32)) -> Option<[f32; 2]> {
    let m = view_projection;
    let clip_x = at.x * m.m11 + at.y * m.m21 + at.z * m.m31 + m.m41;
    let clip_y = at.x * m.m12 + at.y * m.m22 + at.z * m.m32 + m.m42;
    let clip_w = at.x * m.m14 + at.y * m.m24 + at.z * m.m34 + m.m44;
    if clip_w <= 1e-4 {
        return None;
    }
    let (width, height) = (view.0 as f32, view.1 as f32);
    Some([
        (clip_x / clip_w + 1.0) * 0.5 * width,
        (1.0 - clip_y / clip_w) * 0.5 * height,
    ])
}

/// The smallest rectangle of a view of `view` holding the scene points `corners` seen through
/// `view_projection`; `None` when one is behind the camera.
#[must_use]
#[allow(clippy::cast_possible_truncation)] // Pixel counts of a screen.
pub fn projected_place(
    view_projection: &Matrix4x4,
    corners: &[Vector3],
    view: (i32, i32),
) -> Option<Place> {
    let points: Option<Vec<[f32; 2]>> = corners
        .iter()
        .map(|corner| project(view_projection, *corner, view))
        .collect();
    let points = points?;
    let (mut left, mut top, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for [x, y] in points {
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    let place = Place {
        x: left.round() as i32,
        y: top.round() as i32,
        width: (right - left).round() as i32,
        height: (bottom - top).round() as i32,
    };
    (place.width > 0 && place.height > 0).then_some(place)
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
    /// `downloader`. Gives what the interface draws, once the bezel's picture is there.
    pub fn update(&mut self, wanted: Option<Wanted>, downloader: &mut Downloader) -> Option<Shown> {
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
            Picture {
                aspect: wanted.picture_aspect,
                height: Some(wanted.picture.height),
            },
        )
        .map(|layout| layout.centred_on(wanted.picture, wanted.view.1));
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
        Some(Shown {
            layout,
            follow: wanted.follow,
            picture: wanted.picture,
        })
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
        assert_eq!((7, 1), (layout.left.width, layout.side_bar));
        let picture = compose(&image, &geometry, &layout).unwrap();
        assert_eq!((38, 18), (picture.width, picture.height));
        assert!(picture.is_whole());
        let at = |x: u32, y: u32| {
            let index = ((y * picture.width + x) * 4) as usize;
            &picture.rgba[index..index + 4]
        };
        assert_eq!(&[255, 0, 0, 255], at(0, 9));
        assert_eq!(&[255, 0, 0, 255], at(37, 9));
        // The middle of the hole stays transparent, its colour not bled from the sides.
        assert_eq!(0, at(19, 9)[3]);
        // The rim is opaque at the area's edge.
        assert_eq!(
            255,
            at(u32::try_from(layout.area.x - layout.side_bar).unwrap(), 0)[3]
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
            picture: Place {
                x: 6,
                y: 2,
                width: 20,
                height: 14,
            },
            follow: None,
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
