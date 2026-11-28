//! The 256 × 240 pixel frame of the core, uploaded as an RGBA texture for the 2D mode of
//! SPEC-06 REQ-SCN-055 and AMD-009 (Q-022).
//!
//! The core hands out one NES colour index per pixel (SPEC-02 REQ-CORE-048); they are resolved
//! here through the fixed 64-colour table of SPEC-04 §4.1, which is also the table the tiles
//! use. The texture is a direct-colour one for the scene shader, sampled nearest without mipmap
//! like every other NES texture (REQ-E3D-563).

use glow::Texture;
use zax_engine3d::palette::nes_color;

use super::api::{Gl, GlError};
use super::texture_cache::set_nearest_clamp;

/// Width of the pixel frame.
pub const WIDTH: usize = 256;

/// Height of the pixel frame.
pub const HEIGHT: usize = 240;

/// The picture texture, created on first upload; released when dropped.
#[derive(Debug)]
pub struct NesPictureTexture {
    gl: Gl,
    pixels: Vec<u8>,
    handle: Option<Texture>,
    /// Size of the texture allocated: 256 x 240, or larger for a widescreen picture.
    size: (usize, usize),
    /// Lot HD-PACK: the generation of the HD picture the texture holds, if it holds one.
    hd_generation: Option<u64>,
}

impl NesPictureTexture {
    /// Creates the texture for the current context.
    pub fn new(gl: &Gl) -> Self {
        Self {
            gl: gl.clone(),
            pixels: vec![0; WIDTH * HEIGHT * 4],
            handle: None,
            size: (WIDTH, HEIGHT),
            hd_generation: None,
        }
    }

    /// Uploads `indices` (NES colour indices, row 0 first, `height` rows of 256 or of a
    /// widescreen width) with the picture's emphasis, decoded or HD colours (lot FIDPLUS-D2b,
    /// lot HD-PACK; all empty is the palette alone) and returns the texture, or `None` when the
    /// frame has no such size.
    pub fn upload_with_colours(
        &mut self,
        indices: &[u8],
        colours: crate::scene::PictureColours<'_>,
        height: usize,
    ) -> Result<Option<Texture>, GlError> {
        let Some(base) = crate::interop::picture_size(indices.len(), height) else {
            return Ok(None);
        };
        // Lot HD-PACK: the pack's picture, larger, in place of the palette's colours.
        let hd = colours
            .hd
            .and_then(|hd| hd.size_for(base).map(|size| (hd, size)));
        let size = hd.map_or(base, |(_, size)| size);
        if size != self.size {
            // Another size: a new texture of the right size.
            if let Some(handle) = self.handle.take() {
                self.gl.delete_texture(handle);
            }
            self.size = size;
        }
        // Lot HD-PACK: the HD picture already sent is not sent again.
        let generation = hd.map(|(hd, _)| hd.generation);
        if generation.is_some() && generation == self.hd_generation && self.handle.is_some() {
            return Ok(self.handle);
        }
        self.hd_generation = generation;
        self.pixels.resize(size.0 * size.1 * 4, 0);
        if let Some((hd, _)) = hd {
            self.pixels.copy_from_slice(hd.rgba);
        } else {
            self.colour_pixels(indices, colours);
        }
        self.send(size)
    }

    /// The palette's colours of `indices` (with `colours`) into `pixels`.
    fn colour_pixels(&mut self, indices: &[u8], colours: crate::scene::PictureColours<'_>) {
        // AMD-050 REQ-SCN-076: a pixel whose opacity bit is 0 — the universal backdrop for want
        // of an opaque pixel (REQ-CORE-049) — gets alpha 0, which `scene.frag` already rejects
        // in the opaque pass, with no sorting, no separate depth pass and no alpha blending.
        // An **opaque** pixel whose palette colour happens to be the universal backdrop's keeps
        // alpha 255 and stays drawn, which is the whole point of the mask: the index image
        // cannot tell the two apart.
        //
        // This loop already ran once per frame in 2D mode and already wrote alpha 0 for a pixel
        // the overscan leaves out, so the mask costs it one `AND` and one select per pixel, in
        // 2D mode only.
        for (pixel, &byte) in self.pixels.chunks_exact_mut(4).zip(indices) {
            if byte == crate::interop::HIDDEN_PIXEL {
                pixel.copy_from_slice(&[0; 4]);
                continue;
            }
            let color = nes_color(usize::from(byte & crate::interop::PIXEL_COLOR));
            let alpha = if byte & crate::interop::OPAQUE_PIXEL == 0 && !colours.opaque {
                0
            } else {
                255
            };
            pixel.copy_from_slice(&[color.r, color.g, color.b, alpha]);
        }
        if !colours.plain() {
            // Only a frame with emphasis or decoded colours gets here; the loop above stays the
            // plain one.
            for (at, (pixel, &byte)) in self.pixels.chunks_exact_mut(4).zip(indices).enumerate() {
                if byte == crate::interop::HIDDEN_PIXEL {
                    continue;
                }
                let color = colours.color(at, byte);
                pixel[..3].copy_from_slice(&[color.r, color.g, color.b]);
            }
        }
    }

    /// Sends `pixels` (`size`) to the texture, made the first time.
    fn send(&mut self, size: (usize, usize)) -> Result<Option<Texture>, GlError> {
        let gl = &self.gl;
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // At most 1280.
        let (width, height) = (size.0 as i32, size.1 as i32);
        let existing = self.handle;
        let handle = match existing {
            Some(handle) => handle,
            None => gl.create_texture()?,
        };
        gl.bind_texture(glow::TEXTURE_2D, Some(handle));
        gl.pixel_store(glow::UNPACK_ALIGNMENT, 1);
        if existing.is_some() {
            gl.tex_sub_image_2d(glow::TEXTURE_2D, width, height, glow::RGBA, &self.pixels);
        } else {
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                glow::RGBA8,
                width,
                height,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                Some(&self.pixels),
            );
            set_nearest_clamp(gl);
            self.handle = Some(handle);
        }

        gl.pixel_store(glow::UNPACK_ALIGNMENT, 4);
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(Some(handle))
    }
}

impl Drop for NesPictureTexture {
    fn drop(&mut self) {
        if let Some(handle) = self.handle {
            self.gl.delete_texture(handle);
        }
    }
}
