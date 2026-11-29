//! The game's bezel in the Mega Bezel (owner request, 2026-11-28): with the bezel on for the
//! mode (`video.bezel`, `video.bezel_3d`), a Mega Bezel preset gets the sides of the game's bezel
//! as its background, left and right of its own television.
//!
//! The Mega Bezel reads its background from the texture `BackgroundImage`, which the chain is
//! given from memory (owner request, 2026-11-29: no file written for it); its fill mode `SPLIT`
//! (`HSM_BG_FILL_MODE` 1) keeps the aspect of the image's left and right halves and puts them
//! against the window's edges, where a bezel's sides go. The image given is the bezel with its
//! 4:3 area (the rim and the hole) made opaque black: the television covers the middle, and the
//! game's own rim has no place around it.

use std::path::Path;

use super::geometry;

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

/// The background made from the bezel file `bezel` for a window of `aspect` (width over
/// height), as RGBA pixels kept in memory (owner request, 2026-11-29: no file written): its sides
/// against the edges, opaque, each stretched across (never narrowed) to end at the Mega Bezel's
/// television frame ([`FRAME_HALF_WIDTH`]), and black between them (owner remark, 2026-11-28: on
/// a window wider than 16:9 the sides stopped short of the frame). The image keeps the bezel's
/// size; the split fill mode puts each half against its edge at the window's height. Gives its
/// width, height and pixels.
///
/// # Errors
/// The bezel unreadable or not a PNG.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)] // Pixel counts of an image, far below 2^24.
pub fn background(bezel: &Path, aspect: f32) -> Result<(u32, u32, Vec<u8>), String> {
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
    let width = u32::try_from(width).map_err(|error| error.to_string())?;
    let height = u32::try_from(height).map_err(|error| error.to_string())?;
    Ok((width, height, pixels))
}

/// The name of the Mega Bezel's background texture in its presets.
pub const TEXTURE: &str = "BackgroundImage";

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
        let (width, height, image) = background(&bezel, 16.0 / 9.0).unwrap();
        assert_eq!((16, 9), (width, height));
        let at = |x: usize, y: usize| &image[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4];
        assert_eq!(&[255, 0, 0, 255], at(0, 4));
        assert_eq!(&[0, 0, 0, 255], at(8, 4));
        assert_eq!(&[255, 0, 0, 255], at(15, 4));
        let _ = std::fs::remove_dir_all(&root);
    }
}
