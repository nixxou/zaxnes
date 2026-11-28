//! The game's bezel in the Mega Bezel (owner request, 2026-11-28): with the bezel on for the
//! mode (`video.bezel`, `video.bezel_3d`), a Mega Bezel preset gets the sides of the game's bezel
//! as its background, left and right of its own television.
//!
//! The Mega Bezel reads its background from the texture `BackgroundImage`, which a preset that
//! references another one (`#reference`) may replace; its fill mode `SPLIT`
//! (`HSM_BG_FILL_MODE` 1) keeps the aspect of the image's left and right halves and puts them
//! against the window's edges, where a bezel's sides go. The image given is the bezel with its
//! 4:3 area (the rim and the hole) made opaque black: the television covers the middle, and the
//! game's own rim has no place around it.

use std::path::{Path, PathBuf};

use super::geometry;

/// The folder of the backgrounds made from the bezels, under the bezels' folder.
pub const FOLDER: &str = "MegaBezel";

/// How far from the window's centre the Mega Bezel's television frame reaches, over the
/// window's height (measured on its standard presets: it sizes its television to the height).
pub const FRAME_HALF_WIDTH: f32 = 0.645;

/// The window aspects the background is made for, rounded to this step: a window resized by a
/// hair does not make a new one (and compile the preset again).
pub const ASPECT_STEP: f32 = 0.01;

/// The window aspect `aspect` rounded to [`ASPECT_STEP`], in hundredths (a file name's part).
#[must_use]
#[allow(clippy::cast_possible_truncation)] // Window aspects, far below 2^31.
pub fn aspect_bucket(aspect: f32) -> i32 {
    ((aspect / ASPECT_STEP).round() * ASPECT_STEP * 100.0).round() as i32
}

/// The parameters the Mega Bezel is given with the game's bezel as its background: the image
/// split in two halves, each against its edge at its own aspect.
pub const PARAMETERS: &[(&str, f32)] = &[("HSM_BG_FILL_MODE", 1.0)];

/// Writes at `out` the background made from the bezel file `bezel` for a window of `aspect`
/// (width over height): its sides against the edges, opaque, each stretched across (never
/// narrowed) to end at the Mega Bezel's television frame ([`FRAME_HALF_WIDTH`]), and black
/// between them (owner remark, 2026-11-28: on a window wider than 16:9 the sides stopped short
/// of the frame). The image keeps the bezel's size; the split fill mode puts each half against
/// its edge at the window's height.
///
/// # Errors
/// The bezel unreadable or not a PNG, or the file not written.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)] // Pixel counts of an image, far below 2^24.
pub fn write_background(bezel: &Path, out: &Path, aspect: f32) -> Result<(), String> {
    let bytes = std::fs::read(bezel).map_err(|error| error.to_string())?;
    let source =
        zax_render::assets::png_image::decode(&bytes).map_err(|error| format!("{error:?}"))?;
    let (width, height) = (source.width, source.height);
    let area = geometry::picture_area(width, height);
    let side = area.x;
    // The side's width that reaches the frame, in pixels of the bezel (its height the window's),
    // up to the frame and no further (owner remark, 2026-11-28: passing under it, the frame
    // covered a little of the side); at most half the image.
    let reach = ((aspect / 2.0 - FRAME_HALF_WIDTH) * height as f32).round() as usize;
    let wanted = reach.clamp(side, width / 2);
    let mut pixels = vec![0u8; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let at = (y * width + x) * 4;
            // The column of the source this one shows: the left side stretched over 0..wanted,
            // the right one over width - wanted..width, black between.
            let from = if x < wanted {
                Some(x * side / wanted.max(1))
            } else if x >= width - wanted {
                Some(width - 1 - (width - 1 - x) * side / wanted.max(1))
            } else {
                None
            };
            match from {
                Some(column) if side > 0 => {
                    let source_at = (y * width + column) * 4;
                    pixels[at..at + 3].copy_from_slice(&source.pixels[source_at..source_at + 3]);
                    pixels[at + 3] = 255;
                }
                _ => pixels[at + 3] = 255,
            }
        }
    }
    let image = zax_render::assets::ImageData {
        pixels,
        ..source
    };
    let width = u32::try_from(image.width).map_err(|error| error.to_string())?;
    let height = u32::try_from(image.height).map_err(|error| error.to_string())?;
    let png = zax_render::assets::png_image::encode_rgba(width, height, &image.pixels)
        .map_err(|error| format!("{error:?}"))?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let partial = out.with_extension("png.part");
    std::fs::write(&partial, png).map_err(|error| error.to_string())?;
    std::fs::rename(&partial, out).map_err(|error| error.to_string())
}

/// The text of a preset drawing `base` (a Mega Bezel preset) with `background` as its
/// background image.
#[must_use]
pub fn preset_text(base: &Path, background: &Path) -> String {
    let slashes = |path: &Path| path.to_string_lossy().replace('\\', "/");
    format!(
        "#reference \"{}\"\nBackgroundImage = \"{}\"\n",
        slashes(base),
        slashes(background)
    )
}

/// Writes in `folder` the preset drawing `base` with `background` (see [`preset_text`]), named
/// after its text so that another base or background is another file (the shaders compile a
/// preset again only when its path changes); gives its path.
///
/// # Errors
/// The folder or the file not written.
pub fn write_preset(folder: &Path, base: &Path, background: &Path) -> std::io::Result<PathBuf> {
    let text = preset_text(base, background);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let path = folder.join(format!("mega_bezel-game-bezel-{hash:016x}.slangp"));
    if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        std::fs::create_dir_all(folder)?;
        std::fs::write(&path, text)?;
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_background_keeps_the_sides_and_blacks_the_middle() {
        let root =
            std::env::temp_dir().join(format!("zaxnes-mega-bezel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // 16 x 9: the 4:3 area is x 2 to 13. Red sides, a transparent middle.
        let mut pixels = Vec::new();
        for _ in 0..9 {
            for x in 0..16 {
                pixels.extend_from_slice(if (2..14).contains(&x) {
                    &[0, 0, 0, 0]
                } else {
                    &[255, 0, 0, 255]
                });
            }
        }
        let bezel = root.join("bezel.png");
        std::fs::write(
            &bezel,
            zax_render::assets::png_image::encode_rgba(16, 9, &pixels).unwrap(),
        )
        .unwrap();
        let out = root.join("out").join("background.png");
        write_background(&bezel, &out, 16.0 / 9.0).unwrap();
        let image =
            zax_render::assets::png_image::decode(&std::fs::read(&out).unwrap()).unwrap();
        let at = |x: usize, y: usize| &image.pixels[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4];
        assert_eq!(&[255, 0, 0, 255], at(0, 4));
        assert_eq!(&[0, 0, 0, 255], at(8, 4));
        assert_eq!(&[255, 0, 0, 255], at(15, 4));
        // The preset: named after its text, written once.
        let base = Path::new("C:/pack/bezel/Mega_Bezel/Presets/MBZ__3__STD.slangp");
        let first = write_preset(&root, base, &out).unwrap();
        assert_eq!(first, write_preset(&root, base, &out).unwrap());
        let text = std::fs::read_to_string(&first).unwrap();
        assert!(text.starts_with("#reference \"C:/pack/bezel/Mega_Bezel/Presets/MBZ__3__STD.slangp\""));
        assert!(text.contains("BackgroundImage = "));
        let other = write_preset(&root, Path::new("C:/pack/other.slangp"), &out).unwrap();
        assert_ne!(first, other);
        let _ = std::fs::remove_dir_all(&root);
    }
}
