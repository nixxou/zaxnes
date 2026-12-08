//! The robot's own little rasteriser (lot ROB): the scene's triangles, already lit and placed in
//! the camera's space, drawn into one RGBA picture with a depth buffer, so that what is nearer
//! always hides what is behind, whatever the order of the triangles. The picture is then shown as
//! one image of the interface, the same with every renderer and on every platform.
//!
//! Each triangle is clipped against the near plane, filled with a per-pixel depth test,
//! perspective-correct texture coordinates and its flat colour. A small picture is drawn at
//! twice its size in each direction and averaged down, which smooths its edges. The rows are
//! shared between a few threads.

use std::sync::OnceLock;

use zax_platform::ui_image::UiPicture;

use super::model::Texture;

/// The nearest distance in front of the eye that is drawn, in metres.
const NEAR: f32 = 0.01;
/// The most samples a frame draws (its width times its height, supersampling included): above,
/// the picture is drawn at one sample per pixel.
const MOST_SAMPLES: usize = 2_400_000;
/// How many strips of the picture each thread draws.
const STRIPS_A_THREAD: usize = 8;

/// How a triangle is painted: its colour (lit already), its picture, and a second picture laid
/// over it with its own shade (the blocks' markings).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub color: [f32; 4],
    pub texture: Texture,
    pub overlay: Option<(Texture, f32)>,
}

/// One triangle of the scene: its corners in the camera's space (x right, y up, z forward, in
/// metres), their texture coordinates and its paint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    pub corners: [[f32; 3]; 3],
    pub uvs: [[f32; 2]; 3],
    pub paint: Paint,
}

/// How the camera's space lands on the picture: the focal length and the centre, in pixels of
/// the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lens {
    pub focal: f32,
    pub centre: [f32; 2],
}

/// A decoded texture, or the television's picture.
pub struct Image {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Image {
    /// A picture of `width` x `height` pixels from its RGBA bytes, row by row.
    #[must_use]
    pub fn new(width: usize, height: usize, rgba: Vec<u8>) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            rgba,
        }
    }

    /// The texel at `uv` (wrapping), as linear factors 0 to 1.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )] // Coordinates of a 512-texel picture, wrapped into it first.
    fn texel(&self, uv: [f32; 2]) -> [f32; 4] {
        let u = uv[0] - uv[0].floor();
        let v = uv[1] - uv[1].floor();
        let x = ((u * self.width as f32) as usize).min(self.width - 1);
        let y = ((v * self.height as f32) as usize).min(self.height - 1);
        let at = (y * self.width + x) * 4;
        self.rgba.get(at..at + 4).map_or([1.0; 4], |p| {
            [
                f32::from(p[0]) / 255.0,
                f32::from(p[1]) / 255.0,
                f32::from(p[2]) / 255.0,
                f32::from(p[3]) / 255.0,
            ]
        })
    }
}

/// The textures, decoded once; `None` for plain colour (and for a file that would not decode).
fn image(texture: Texture) -> Option<&'static Image> {
    static IMAGES: OnceLock<Vec<Option<Image>>> = OnceLock::new();
    let images = IMAGES.get_or_init(|| {
        Texture::ALL
            .iter()
            .map(|texture| {
                let file = texture.file()?;
                let image = zax_render::assets::png_image::decode(file).ok()?;
                let (width, height) = (image.width, image.height);
                (width > 0 && height > 0 && image.pixels.len() == width * height * 4).then_some(
                    Image {
                        width,
                        height,
                        rgba: image.pixels,
                    },
                )
            })
            .collect()
    });
    let index = Texture::ALL.iter().position(|t| *t == texture)?;
    images.get(index)?.as_ref()
}

/// A triangle on the picture, ready to fill.
struct Flat<'a> {
    points: [[f32; 2]; 3],
    /// 1 / z at each corner.
    inverse: [f32; 3],
    /// The texture coordinates divided by z.
    uvs: [[f32; 2]; 3],
    /// Twice the area, positive (the corners turn the same way for every triangle).
    area: f32,
    rows: (f32, f32),
    columns: (f32, f32),
    plain: [u8; 4],
    color: [f32; 4],
    texture: Option<&'a Image>,
    overlay: Option<(&'a Image, f32)>,
}

/// The scene drawn on a picture of `width` x `height` pixels, nothing (transparent) where no
/// triangle lands; `screen` is the picture of [`Texture::Screen`].
#[must_use]
pub fn render(
    triangles: &[Triangle],
    lens: Lens,
    width: usize,
    height: usize,
    screen: Option<&Image>,
) -> UiPicture {
    let width = width.max(1);
    let height = height.max(1);
    let samples = if width * height * 4 <= MOST_SAMPLES {
        2
    } else {
        1
    };
    let (big_width, big_height) = (width * samples, height * samples);
    #[allow(clippy::cast_precision_loss)] // 1 or 2.
    let factor = samples as f32;
    let lens = Lens {
        focal: lens.focal * factor,
        centre: [lens.centre[0] * factor, lens.centre[1] * factor],
    };
    let flats = prepare(triangles, lens, big_width, big_height, screen);
    let mut rgba = vec![0_u8; width * height * 4];
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .clamp(1, 4);
    // Strips of whole output rows, each cleared, drawn and averaged down by one thread; the
    // threads take every so many strips, so that the busy middle of the picture is shared.
    let rows = height.div_ceil(threads * STRIPS_A_THREAD).max(1);
    let strip = rows * samples * big_width;
    CANVAS.with_borrow_mut(|(color, depth)| {
        color.resize(big_width * big_height, [0; 4]);
        depth.resize(big_width * big_height, 0.0);
        let mut work: Vec<Vec<_>> = (0..threads).map(|_| Vec::new()).collect();
        for (index, strip) in color
            .chunks_mut(strip)
            .zip(depth.chunks_mut(strip))
            .zip(rgba.chunks_mut(rows * width * 4))
            .enumerate()
        {
            if let Some(list) = work.get_mut(index % threads) {
                list.push((index, strip));
            }
        }
        let flats = &flats;
        let draw = move |list: Vec<_>| {
            for (index, ((colors, depths), out)) in list {
                let (colors, depths): (&mut [[u8; 4]], &mut [f32]) = (colors, depths);
                let out: &mut [u8] = out;
                colors.fill([0; 4]);
                depths.fill(0.0);
                let first = index * rows * samples;
                let last = first + colors.len() / big_width;
                for flat in flats {
                    fill(flat, colors, depths, big_width, (first, last));
                }
                if samples == 1 {
                    for (pixel, colour) in out.chunks_exact_mut(4).zip(colors.iter()) {
                        pixel.copy_from_slice(colour);
                    }
                } else {
                    shrink(colors, out, width);
                }
            }
        };
        // One thread's worth of work is done here: a build without threads (the web's) can
        // start none.
        if let [_] = work[..] {
            work.into_iter().for_each(draw);
        } else {
            std::thread::scope(|scope| {
                for list in work {
                    scope.spawn(move || draw(list));
                }
            });
        }
    });
    UiPicture {
        width: u32::try_from(width).unwrap_or(0),
        height: u32::try_from(height).unwrap_or(0),
        rgba,
    }
}

thread_local! {
    /// The colour and depth buffers, kept from a frame to the next.
    static CANVAS: std::cell::RefCell<(Vec<[u8; 4]>, Vec<f32>)> =
        const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

/// Clips the triangles against the near plane and puts them on the picture.
fn prepare<'a>(
    triangles: &[Triangle],
    lens: Lens,
    width: usize,
    height: usize,
    screen: Option<&'a Image>,
) -> Vec<Flat<'a>> {
    #[allow(clippy::cast_precision_loss)] // Pixel counts of a screen.
    let (right, bottom) = (width as f32, height as f32);
    let mut flats = Vec::with_capacity(triangles.len());
    for triangle in triangles {
        let corners: [([f32; 3], [f32; 2]); 3] =
            std::array::from_fn(|k| (triangle.corners[k], triangle.uvs[k]));
        let polygon = clip(&corners);
        let Some(first) = polygon.first() else {
            continue;
        };
        for pair in polygon[1..].windows(2) {
            let flat = flatten([*first, pair[0], pair[1]], &triangle.paint, lens, screen);
            if let Some(flat) = flat.filter(|flat| {
                flat.columns.1 >= 0.0
                    && flat.columns.0 < right
                    && flat.rows.1 >= 0.0
                    && flat.rows.0 < bottom
            }) {
                flats.push(flat);
            }
        }
    }
    flats
}

/// The part of the triangle in front of the near plane: none, three or four corners.
fn clip(corners: &[([f32; 3], [f32; 2]); 3]) -> Vec<([f32; 3], [f32; 2])> {
    if corners.iter().all(|(point, _)| point[2] >= NEAR) {
        return corners.to_vec();
    }
    let mut out = Vec::with_capacity(4);
    for k in 0..3 {
        let (a, ua) = corners[k];
        let (b, ub) = corners[(k + 1) % 3];
        if a[2] >= NEAR {
            out.push((a, ua));
        }
        if (a[2] >= NEAR) != (b[2] >= NEAR) {
            let t = (NEAR - a[2]) / (b[2] - a[2]);
            let point = std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * t);
            let uv = std::array::from_fn(|axis| ua[axis] + (ub[axis] - ua[axis]) * t);
            out.push((point, uv));
        }
    }
    if out.len() < 3 {
        out.clear();
    }
    out
}

/// One clipped triangle projected on the picture; `None` when it covers no area.
fn flatten<'a>(
    corners: [([f32; 3], [f32; 2]); 3],
    paint: &Paint,
    lens: Lens,
    screen: Option<&'a Image>,
) -> Option<Flat<'a>> {
    let mut points = [[0.0_f32; 2]; 3];
    let mut inverse = [0.0_f32; 3];
    let mut uvs = [[0.0_f32; 2]; 3];
    for (k, (point, uv)) in corners.iter().enumerate() {
        let w = 1.0 / point[2];
        points[k] = [
            lens.centre[0] + point[0] * w * lens.focal,
            lens.centre[1] - point[1] * w * lens.focal,
        ];
        inverse[k] = w;
        uvs[k] = [uv[0] * w, uv[1] * w];
    }
    let mut area = edge(points[0], points[1], points[2]);
    if !area.is_finite() || area.abs() < 1e-6 {
        return None;
    }
    if area < 0.0 {
        points.swap(1, 2);
        inverse.swap(1, 2);
        uvs.swap(1, 2);
        area = -area;
    }
    let low = |axis: usize| points.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
    let high = |axis: usize| {
        points
            .iter()
            .map(|p| p[axis])
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let lookup = |texture: Texture| {
        if texture == Texture::Screen {
            screen
        } else {
            image(texture)
        }
    };
    let texture = lookup(paint.texture);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to 0..=255.
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let plain = [
        byte(paint.color[0]),
        byte(paint.color[1]),
        byte(paint.color[2]),
        255,
    ];
    Some(Flat {
        points,
        inverse,
        uvs,
        area,
        rows: (low(1), high(1)),
        columns: (low(0), high(0)),
        plain,
        color: paint.color,
        texture,
        overlay: paint
            .overlay
            .and_then(|(overlay, shade)| lookup(overlay).map(|image| (image, shade))),
    })
}

/// Twice the signed area of `a`, `b`, `p`.
fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// Fills `flat` in the rows `first..last` of the picture, whose band `colors` and `depths` hold.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // Pixel coordinates, clamped to the picture first.
fn fill(
    flat: &Flat,
    colors: &mut [[u8; 4]],
    depths: &mut [f32],
    width: usize,
    (first, last): (usize, usize),
) {
    let top = flat.rows.0.floor().max(first as f32) as usize;
    let bottom = (flat.rows.1.ceil().max(0.0) as usize).min(last);
    let left = flat.columns.0.floor().max(0.0) as usize;
    let right = (flat.columns.1.ceil().max(0.0) as usize).min(width);
    if top >= bottom || left >= right {
        return;
    }
    let [a, b, c] = flat.points;
    // The edge functions step by a constant along a row, and so does 1 / z.
    let steps = [-(c[1] - b[1]), -(a[1] - c[1]), -(b[1] - a[1])];
    let to_area = 1.0 / flat.area;
    let inverse_step =
        (steps[0] * flat.inverse[0] + steps[1] * flat.inverse[1] + steps[2] * flat.inverse[2])
            * to_area;
    let flat_colour = flat.texture.is_none() && flat.overlay.is_none();
    for y in top..bottom {
        let centre = [left as f32 + 0.5, y as f32 + 0.5];
        let start = [edge(b, c, centre), edge(c, a, centre), edge(a, b, centre)];
        // The columns where the three edge functions are not negative.
        let (mut from, mut to) = (0.0_f32, (right - left) as f32 - 1.0);
        for (weight, step) in start.iter().zip(steps) {
            if step > 0.0 {
                from = from.max((-weight / step).ceil());
            } else if step < 0.0 {
                to = to.min((weight / -step).floor());
            } else if *weight < 0.0 {
                to = -1.0;
            }
        }
        if from > to {
            continue;
        }
        let (from, to) = (from as usize, to as usize);
        let at = (y - first) * width + left;
        let (Some(depth_row), Some(colour_row)) = (
            depths.get_mut(at + from..=at + to),
            colors.get_mut(at + from..=at + to),
        ) else {
            continue;
        };
        let offset = from as f32;
        let mut weights = [
            start[0] + steps[0] * offset,
            start[1] + steps[1] * offset,
            start[2] + steps[2] * offset,
        ];
        let mut inverse = (weights[0] * flat.inverse[0]
            + weights[1] * flat.inverse[1]
            + weights[2] * flat.inverse[2])
            * to_area;
        for (depth, pixel) in depth_row.iter_mut().zip(colour_row) {
            if inverse > *depth {
                *depth = inverse;
                *pixel = if flat_colour {
                    flat.plain
                } else {
                    shade(flat, weights, inverse * flat.area)
                };
            }
            inverse += inverse_step;
            weights[0] += steps[0];
            weights[1] += steps[1];
            weights[2] += steps[2];
        }
    }
}

/// The colour of `flat` at the point of barycentric `weights` (not normalised; `inverse` is
/// their sum weighting 1 / z).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to 0..=255.
fn shade(flat: &Flat, weights: [f32; 3], inverse: f32) -> [u8; 4] {
    let uv = [
        (weights[0] * flat.uvs[0][0] + weights[1] * flat.uvs[1][0] + weights[2] * flat.uvs[2][0])
            / inverse,
        (weights[0] * flat.uvs[0][1] + weights[1] * flat.uvs[1][1] + weights[2] * flat.uvs[2][1])
            / inverse,
    ];
    let base = flat.texture.map_or([1.0; 4], |image| image.texel(uv));
    let mut rgb = [
        base[0] * flat.color[0],
        base[1] * flat.color[1],
        base[2] * flat.color[2],
    ];
    if let Some((overlay, light)) = flat.overlay {
        let over = overlay.texel(uv);
        for (value, top) in rgb.iter_mut().zip(over) {
            *value = *value * (1.0 - over[3]) + top * light * over[3];
        }
    }
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), 255]
}

/// The rows of `color`, drawn at twice the size, averaged down into `out`, `width` pixels a row,
/// their colours weighted by their cover so that the edges fade out rather than darken.
#[allow(clippy::cast_possible_truncation)] // Averages of bytes.
fn shrink(color: &[[u8; 4]], out: &mut [u8], width: usize) {
    let big = width * 2;
    for (pairs, row) in color
        .chunks_exact(big * 2)
        .zip(out.chunks_exact_mut(width * 4))
    {
        let (upper, lower) = pairs.split_at(big);
        for ((pixel, up), down) in row
            .chunks_exact_mut(4)
            .zip(upper.chunks_exact(2))
            .zip(lower.chunks_exact(2))
        {
            let mut sum = [0_u32; 4];
            for sample in [up[0], up[1], down[0], down[1]] {
                let alpha = u32::from(sample[3]);
                for k in 0..3 {
                    sum[k] += u32::from(sample[k]) * alpha;
                }
                sum[3] += alpha;
            }
            let cover = sum[3];
            if let (Some(red), Some(green), Some(blue)) = (
                sum[0].checked_div(cover),
                sum[1].checked_div(cover),
                sum[2].checked_div(cover),
            ) {
                pixel.copy_from_slice(&[red as u8, green as u8, blue as u8, (cover / 4) as u8]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(color: [f32; 4]) -> Paint {
        Paint {
            color,
            texture: Texture::White,
            overlay: None,
        }
    }

    fn square(z: f32, color: [f32; 4]) -> [Triangle; 2] {
        let corners = [
            [-1.0, -1.0, z],
            [1.0, -1.0, z],
            [1.0, 1.0, z],
            [-1.0, 1.0, z],
        ];
        [
            Triangle {
                corners: [corners[0], corners[1], corners[2]],
                uvs: [[0.0; 2]; 3],
                paint: plain(color),
            },
            Triangle {
                corners: [corners[0], corners[2], corners[3]],
                uvs: [[0.0; 2]; 3],
                paint: plain(color),
            },
        ]
    }

    #[test]
    fn the_nearer_triangle_hides_the_farther_whatever_their_order() {
        let lens = Lens {
            focal: 5.0,
            centre: [16.0, 16.0],
        };
        let red = [1.0, 0.0, 0.0, 1.0];
        let blue = [0.0, 0.0, 1.0, 1.0];
        let mut near_first = square(1.0, red).to_vec();
        near_first.extend(square(2.0, blue));
        let mut far_first = square(2.0, blue).to_vec();
        far_first.extend(square(1.0, red));
        for scene in [near_first, far_first] {
            let picture = render(&scene, lens, 32, 32, None);
            let middle = (16 * 32 + 16) * 4;
            assert_eq!(&[255, 0, 0, 255], &picture.rgba[middle..middle + 4]);
            assert_eq!(&[0, 0, 0, 0], &picture.rgba[0..4]);
        }
    }

    #[test]
    fn a_triangle_crossing_the_eye_is_clipped_not_lost() {
        let lens = Lens {
            focal: 20.0,
            centre: [16.0, 16.0],
        };
        let triangle = Triangle {
            corners: [[-1.0, -0.5, -1.0], [1.0, -0.5, -1.0], [0.0, -0.5, 3.0]],
            uvs: [[0.0; 2]; 3],
            paint: plain([0.0, 1.0, 0.0, 1.0]),
        };
        let picture = render(&[triangle], lens, 32, 32, None);
        assert!(picture.rgba.chunks(4).any(|pixel| pixel[1] == 255));
    }
}
