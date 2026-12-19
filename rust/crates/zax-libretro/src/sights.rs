//! LIBRETRO-PORTABLE L2: the players' own sights, as the application's (`zax-app/src/ui/
//! crosshairs.rs`): the PNG files of `<system folder>/Zaxnes/crosshairs`, one chosen for the
//! Zapper of each port by an option, drawn where it aims in place of the cross. The folder is
//! read once, when the core is first asked for its options.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use zax_hdpacks::image::Rgba;

/// How many sights the folder may hold, as the application.
pub const MOST: usize = 64;
/// The longest side a sight may have, in pixels: larger files are left out.
pub const LARGEST: u32 = 512;
/// A sight is drawn the size it has on a screen this many lines high (the application draws it
/// at its own size on the screen): on the game's 240 lines a 32-pixel sight is 10.7 pixels.
pub const REFERENCE_LINES: f32 = 720.0;

/// One sight of the folder: its file name, which the option shows, and its picture.
#[derive(Debug, Clone)]
pub struct Sight {
    pub name: String,
    pub picture: Arc<Rgba>,
}

static SIGHTS: Mutex<Option<Vec<Sight>>> = Mutex::new(None);

/// The sights of `folder`, by name: the PNG pictures of at most [`LARGEST`] pixels a side,
/// [`MOST`] of them.
#[must_use]
pub fn read_folder(folder: &Path) -> Vec<Sight> {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            let picture = Rgba::from_png(&std::fs::read(&path).ok()?).ok()?;
            (picture.width > 0
                && picture.height > 0
                && picture.width.max(picture.height) <= LARGEST)
                .then(|| Sight {
                    name,
                    picture: Arc::new(picture),
                })
        })
        .take(MOST)
        .collect()
}

/// Reads the sights of `<system>/Zaxnes/crosshairs` the first time (made if it is not there),
/// none without a system folder.
pub fn ensure(system: Option<&Path>) {
    let mut sights = SIGHTS.lock().unwrap_or_else(PoisonError::into_inner);
    if sights.is_none() {
        *sights = Some(system.map_or_else(Vec::new, |system| {
            let folder = system.join("Zaxnes").join("crosshairs");
            // The players' default sights, written once so that the player can change them.
            zax_ports::sights::install_defaults(&folder);
            read_folder(&folder)
        }));
    }
}

/// The names of the sights read.
#[must_use]
pub fn names() -> Vec<String> {
    SIGHTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map_or_else(Vec::new, |sights| sights.iter().map(|sight| sight.name.clone()).collect())
}

/// The picture of the sight `name`; none for the cross (an empty name) or a file not read.
#[must_use]
pub fn picture(name: &str) -> Option<Arc<Rgba>> {
    if name.is_empty() {
        return None;
    }
    SIGHTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()?
        .iter()
        .find(|sight| sight.name.eq_ignore_ascii_case(name))
        .map(|sight| Arc::clone(&sight.picture))
}

/// The sight the option value `name` asks for the Zapper of player `player` (0 the first):
/// no name is the player's default sight (red, blue), the built-in cross none.
#[must_use]
pub fn picture_for(name: &str, player: usize) -> Option<Arc<Rgba>> {
    if name == zax_ports::sights::BUILT_IN_CROSS {
        None
    } else if name.is_empty() {
        picture(zax_ports::sights::default_file(player))
    } else {
        picture(name)
    }
}

/// The size the sight `picture` is drawn at on a picture `lines` high, in its pixels: at least
/// one.
#[must_use]
pub fn drawn_size(picture: &Rgba, lines: u32) -> (u32, u32) {
    #[allow(clippy::cast_precision_loss)] // Sizes of pictures.
    let scale = lines as f32 / REFERENCE_LINES;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    let side = |pixels: u32| ((pixels as f32 * scale).round() as u32).max(1);
    (side(picture.width), side(picture.height))
}

/// The pixel of `picture` at `(x, y)` of its drawn size `(width, height)`, the nearest one.
#[must_use]
pub fn sample(picture: &Rgba, (width, height): (u32, u32), x: u32, y: u32) -> [u8; 4] {
    let along = |at: u32, side: u32, drawn: u32| {
        u32::try_from(u64::from(at) * u64::from(side) / u64::from(drawn.max(1))).unwrap_or(side)
    };
    let (sx, sy) = (along(x, picture.width, width), along(y, picture.height, height));
    picture.get(
        sx.min(picture.width.saturating_sub(1)),
        sy.min(picture.height.saturating_sub(1)),
    )
}

/// `colour` (straight alpha) over the 0RGB pixel `under`.
#[must_use]
pub fn blend(under: u32, [r, g, b, a]: [u8; 4]) -> u32 {
    let mix = |over: u8, shift: u32| -> u32 {
        let under = (under >> shift) & 0xFF;
        let alpha = u32::from(a);
        (u32::from(over) * alpha + under * (255 - alpha) + 127) / 255
    };
    (mix(r, 16) << 16) | (mix(g, 8) << 8) | mix(b, 0)
}

/// Draws `picture` centred on `(x, y)` of the 0RGB picture `frame`, `width` by `height`.
pub fn draw(frame: &mut [u32], (width, height): (i32, i32), picture: &Rgba, (x, y): (i32, i32)) {
    let size = drawn_size(picture, u32::try_from(height).unwrap_or(240));
    let (w, h) = (
        i32::try_from(size.0).unwrap_or(1),
        i32::try_from(size.1).unwrap_or(1),
    );
    for dy in 0..h {
        for dx in 0..w {
            let (px, py) = (x - w / 2 + dx, y - h / 2 + dy);
            if px < 0 || py < 0 || px >= width || py >= height {
                continue;
            }
            let colour = sample(
                picture,
                size,
                u32::try_from(dx).unwrap_or(0),
                u32::try_from(dy).unwrap_or(0),
            );
            if colour[3] == 0 {
                continue;
            }
            if let Some(pixel) = frame.get_mut(usize::try_from(py * width + px).unwrap_or(usize::MAX)) {
                *pixel = blend(*pixel, colour);
            }
        }
    }
}

/// The runs of opaque pixels (alpha at least half) of `picture` drawn `size` big, row by row:
/// `(x, y, length, colour)`, a colour's neighbours of the same colour in one run. The 3D draws
/// each run as one rectangle.
#[must_use]
pub fn opaque_runs(picture: &Rgba, size: (u32, u32)) -> Vec<(u32, u32, u32, [u8; 3])> {
    let mut runs = Vec::new();
    for y in 0..size.1 {
        let mut current: Option<(u32, u32, [u8; 3])> = None;
        for x in 0..size.0 {
            let [r, g, b, a] = sample(picture, size, x, y);
            let colour = (a >= 128).then_some([r, g, b]);
            match (current, colour) {
                (Some((start, length, run)), Some(colour)) if run == colour => {
                    current = Some((start, length + 1, run));
                }
                (previous, colour) => {
                    if let Some((start, length, run)) = previous {
                        runs.push((start, y, length, run));
                    }
                    current = colour.map(|colour| (x, 1, colour));
                }
            }
        }
        if let Some((start, length, run)) = current {
            runs.push((start, y, length, run));
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Rgba {
        // 4 by 2: red, clear, red, red / blue, blue, half white, clear.
        let mut picture = Rgba::new(4, 2, [0, 0, 0, 0]);
        let set = |picture: &mut Rgba, x: usize, y: usize, colour: [u8; 4]| {
            let at = (y * 4 + x) * 4;
            picture.data[at..at + 4].copy_from_slice(&colour);
        };
        set(&mut picture, 0, 0, [255, 0, 0, 255]);
        set(&mut picture, 2, 0, [255, 0, 0, 255]);
        set(&mut picture, 3, 0, [255, 0, 0, 255]);
        set(&mut picture, 0, 1, [0, 0, 255, 255]);
        set(&mut picture, 1, 1, [0, 0, 255, 255]);
        set(&mut picture, 2, 1, [255, 255, 255, 128]);
        picture
    }

    #[test]
    fn the_runs_join_one_colour_and_leave_the_clear_pixels() {
        let runs = opaque_runs(&picture(), (4, 2));
        assert_eq!(
            vec![
                (0, 0, 1, [255, 0, 0]),
                (2, 0, 2, [255, 0, 0]),
                (0, 1, 2, [0, 0, 255]),
                (2, 1, 1, [255, 255, 255]),
            ],
            runs
        );
    }

    #[test]
    fn a_sight_is_blended_over_the_picture_at_the_reference_size() {
        assert_eq!(0x00FF_0000, blend(0x0000_00FF, [255, 0, 0, 255]));
        assert_eq!(0x0000_00FF, blend(0x0000_00FF, [255, 0, 0, 0]));
        assert_eq!(0x0080_007F, blend(0x0000_00FF, [255, 0, 0, 128]));
        // 32 pixels at 720 lines: 11 on the game's 240.
        let big = Rgba::new(32, 32, [255, 255, 255, 255]);
        assert_eq!((11, 11), drawn_size(&big, 240));
        let mut frame = vec![0_u32; 64 * 64];
        draw(&mut frame, (64, 64), &big, (32, 32));
        assert_eq!(0x00FF_FFFF, frame[32 * 64 + 32]);
        assert_eq!(0, frame[0]);
    }
}
