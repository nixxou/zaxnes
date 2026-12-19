//! The offscreen framebuffer the scene is drawn into before it is blitted onto the window
//! (`OffscreenFramebuffer`), and the read-back of the window for captures. The application
//! forbids `unsafe`, and every GL call is unsafe in `glow`, so the calls live here.

use std::num::NonZeroU32;
use std::rc::Rc;

use glow::HasContext;

use crate::PlatformError;

/// A colour texture and a depth-stencil renderbuffer behind one framebuffer object.
pub struct OffscreenFramebuffer {
    gl: Rc<glow::Context>,
    framebuffer: Option<glow::Framebuffer>,
    color_texture: Option<glow::Texture>,
    depth_buffer: Option<glow::Renderbuffer>,
    /// The size of the picture, at the bottom left of the buffers.
    width: i32,
    height: i32,
    /// The size of the buffers: the picture's, or more ([`Self::resize_within`]).
    capacity: (i32, i32),
}

impl OffscreenFramebuffer {
    /// Allocates a framebuffer of at least one pixel in each direction.
    ///
    /// # Errors
    /// The framebuffer could not be created or is incomplete.
    pub fn new(gl: Rc<glow::Context>, width: i32, height: i32) -> Result<Self, PlatformError> {
        let mut buffer = Self {
            gl,
            framebuffer: None,
            color_texture: None,
            depth_buffer: None,
            width: 0,
            height: 0,
            capacity: (0, 0),
        };
        buffer.allocate(width.max(1), height.max(1))?;
        Ok(buffer)
    }

    /// The size of the buffers, at least the picture's.
    #[must_use]
    pub const fn capacity(&self) -> (i32, i32) {
        self.capacity
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> i32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> i32 {
        self.height
    }

    /// The colour texture the picture is drawn into (lot POTATO-GL: the chain's source). The
    /// picture fills it only when its capacity is its size ([`Self::resize`]).
    #[must_use]
    pub const fn color_texture(&self) -> Option<glow::Texture> {
        self.color_texture
    }

    /// The framebuffer object's name, for the renderer's target.
    #[must_use]
    pub fn handle(&self) -> Option<NonZeroU32> {
        self.framebuffer.map(|framebuffer| framebuffer.0)
    }

    /// Reallocates the buffers when the size changed.
    ///
    /// # Errors
    /// The new framebuffer could not be created or is incomplete.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), PlatformError> {
        self.resize_within(width, height, (width, height))
    }

    /// Makes the picture `width` x `height` inside buffers of `capacity` (or of the picture's
    /// size when it is larger): a picture whose size changes often within that room (the
    /// automatic resolution) is drawn into part of the buffers, which are reallocated only when
    /// the room changes.
    ///
    /// # Errors
    /// The new framebuffer could not be created or is incomplete.
    pub fn resize_within(
        &mut self,
        width: i32,
        height: i32,
        capacity: (i32, i32),
    ) -> Result<(), PlatformError> {
        let (width, height) = (width.max(1), height.max(1));
        let capacity = (width.max(capacity.0), height.max(capacity.1));
        if capacity != self.capacity {
            self.release();
            self.allocate(capacity.0, capacity.1)?;
        }
        self.width = width;
        self.height = height;
        Ok(())
    }

    /// Copies the buffer onto the default framebuffer, stretched to `window_width` x
    /// `window_height` pixels `bottom` pixels above the window's bottom (the touch pad's band in
    /// portrait), filtered bilinearly (REQ-SCN-063).
    pub fn blit_to_default_framebuffer(&self, window_width: i32, window_height: i32, bottom: i32) {
        self.blit_into_window(0, bottom, window_width, window_height);
    }

    /// Copies the buffer onto the rectangle of the default framebuffer whose bottom-left corner
    /// is `(x, bottom)`, stretched to `width` x `height` (lot SBS: one eye in each half).
    pub fn blit_into_window(&self, x: i32, bottom: i32, width: i32, height: i32) {
        let (x, bottom) = (x.max(0), bottom.max(0));
        // SAFETY: plain GL calls on the context this buffer was created with, which is current
        // on the calling thread (the application is single-threaded).
        unsafe {
            self.gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, self.framebuffer);
            self.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            self.gl.blit_framebuffer(
                0,
                0,
                self.width,
                self.height,
                x,
                bottom,
                x + width.max(1),
                bottom + height.max(1),
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
    }

    /// Reads the buffer back as `width` x `height` RGB, nearest-sampled, rows top to bottom:
    /// the thumbnails of the save states and covers. `None` for an empty size.
    #[must_use]
    pub fn read_scaled_rgb(&self, width: i32, height: i32) -> Option<Vec<u8>> {
        let (target_width, target_height) =
            (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
        let (source_width, source_height) = (
            usize::try_from(self.width).ok()?,
            usize::try_from(self.height).ok()?,
        );
        if source_width == 0 || source_height == 0 || target_width == 0 || target_height == 0 {
            return None;
        }
        let mut source = vec![0_u8; source_width * source_height * 4];
        // SAFETY: `source` holds `width * height * 4` bytes, the size of the RGBA read.
        unsafe {
            self.gl
                .bind_framebuffer(glow::READ_FRAMEBUFFER, self.framebuffer);
            self.gl.read_pixels(
                0,
                0,
                self.width,
                self.height,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut source)),
            );
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        }
        // GL reads rows bottom-up, so the vertical axis is flipped here.
        let mut target = vec![0_u8; target_width * target_height * 3];
        for y in 0..target_height {
            let source_y = (source_height - 1).saturating_sub(y * source_height / target_height);
            for x in 0..target_width {
                let source_x = (x * source_width / target_width).min(source_width - 1);
                let from = (source_y * source_width + source_x) * 4;
                let to = (y * target_width + x) * 3;
                target[to..to + 3].copy_from_slice(&source[from..from + 3]);
            }
        }
        Some(target)
    }

    fn allocate(&mut self, width: i32, height: i32) -> Result<(), PlatformError> {
        self.width = width;
        self.height = height;
        let gl = Rc::clone(&self.gl);
        // SAFETY: plain GL calls on the current context; the objects created are owned by
        // `self` and deleted by `release`.
        let status = unsafe {
            let framebuffer = gl.create_framebuffer().map_err(PlatformError::from)?;
            self.framebuffer = Some(framebuffer);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
            let texture = gl.create_texture().map_err(PlatformError::from)?;
            self.color_texture = Some(texture);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                enum_i32(glow::RGBA8),
                width,
                height,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            for (parameter, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, enum_i32(value));
            }
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            );
            gl.bind_texture(glow::TEXTURE_2D, None);
            let depth = gl.create_renderbuffer().map_err(PlatformError::from)?;
            self.depth_buffer = Some(depth);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH24_STENCIL8, width, height);
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_STENCIL_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(depth),
            );
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            status
        };
        if status != glow::FRAMEBUFFER_COMPLETE {
            self.release();
            return Err(PlatformError::from(format!(
                "Offscreen framebuffer {width}x{height} is incomplete: {status:#x}."
            )));
        }
        // Recorded once the buffers exist: after a failure, the next resize tries again.
        self.capacity = (width, height);
        Ok(())
    }

    fn release(&mut self) {
        self.capacity = (0, 0);
        // SAFETY: deletes the objects `allocate` created, on the same context.
        unsafe {
            if let Some(depth) = self.depth_buffer.take() {
                self.gl.delete_renderbuffer(depth);
            }
            if let Some(texture) = self.color_texture.take() {
                self.gl.delete_texture(texture);
            }
            if let Some(framebuffer) = self.framebuffer.take() {
                self.gl.delete_framebuffer(framebuffer);
            }
        }
    }
}

impl Drop for OffscreenFramebuffer {
    fn drop(&mut self) {
        self.release();
    }
}

/// A GL enumerant as the signed integer the parameter calls take; they are all far below 2^31.
fn enum_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(0)
}

/// Reads the window's own framebuffer as RGB, rows top to bottom, for the capture options of
/// the command line.
#[must_use]
pub fn read_window_rgb(gl: &glow::Context, width: i32, height: i32) -> Vec<u8> {
    let (columns, rows) = (
        usize::try_from(width).unwrap_or(0),
        usize::try_from(height).unwrap_or(0),
    );
    let mut pixels = vec![0_u8; columns * rows * 3];
    // SAFETY: `pixels` holds `width * height * 3` bytes, the size of the RGB read with a pack
    // alignment of 1.
    unsafe {
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        gl.read_pixels(
            0,
            0,
            width,
            height,
            glow::RGB,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixels)),
        );
    }
    let stride = columns * 3;
    let mut flipped = Vec::with_capacity(pixels.len());
    for row in (0..rows).rev() {
        flipped.extend_from_slice(&pixels[row * stride..(row + 1) * stride]);
    }
    flipped
}

/// Binds the window's own framebuffer, sets the viewport to the whole window and clears the
/// colour, which is where the offscreen buffer is blitted and the interface drawn.
pub fn begin_window_pass(gl: &glow::Context, width: i32, height: i32) {
    // SAFETY: plain GL state calls on the current context.
    unsafe {
        gl.viewport(0, 0, width, height);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        // Black, not whatever the scene renderer cleared with last: the window shows outside
        // the scene picture (the touch pad's band in portrait).
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
    }
}

/// The renderer and version strings of the GL context, for the log and the statistics.
#[must_use]
pub fn gl_strings(gl: &glow::Context) -> (String, String) {
    // SAFETY: reads two constant strings of the current context.
    unsafe {
        (
            gl.get_parameter_string(glow::RENDERER),
            gl.get_parameter_string(glow::VERSION),
        )
    }
}

/// A warning line when the GL renderer is a software rasteriser (Mesa llvmpipe, softpipe,
/// swrast): on a handheld that means the GPU driver was not picked up and every pixel is drawn
/// by the CPU.
#[must_use]
pub fn software_renderer_warning(gl: &glow::Context) -> Option<String> {
    let (renderer, _) = gl_strings(gl);
    is_software_renderer(&renderer).then(|| {
        format!(
            "WARNING: GL_RENDERER '{renderer}' is a software rasteriser; the GPU driver is not \
             in use and the frame rate will be very low"
        )
    })
}

/// Whether `renderer` (`GL_RENDERER`) names a software rasteriser.
#[must_use]
pub fn is_software_renderer(renderer: &str) -> bool {
    let renderer = renderer.to_ascii_lowercase();
    ["llvmpipe", "softpipe", "swrast", "software"]
        .iter()
        .any(|name| renderer.contains(name))
}

/// One line describing what the GL driver provides (`GL_VERSION`, `GL_RENDERER`, `GL_VENDOR` and
/// `GL_SHADING_LANGUAGE_VERSION`), for the start-up log of handheld devices.
#[must_use]
pub fn gl_report(gl: &glow::Context) -> String {
    // SAFETY: reads constant strings of the current context.
    let (version, renderer, vendor, glsl) = unsafe {
        (
            gl.get_parameter_string(glow::VERSION),
            gl.get_parameter_string(glow::RENDERER),
            gl.get_parameter_string(glow::VENDOR),
            gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION),
        )
    };
    format!(
        "GL_VERSION='{version}' GL_RENDERER='{renderer}' GL_VENDOR='{vendor}' \
         GL_SHADING_LANGUAGE_VERSION='{glsl}'"
    )
}
