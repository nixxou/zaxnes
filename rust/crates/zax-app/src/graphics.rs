//! What the loop draws with: the GL renderer over the window's GL context (every build), or,
//! with the `wgpu` feature, the wgpu renderer over the window's wgpu display (`video.backend`,
//! `--backend`). The picture of the scene is the host's view of the game either way.

use std::path::Path;
use std::rc::Rc;

use zax_engine3d::instance::InstanceRef;
use zax_platform::framebuffer::{self, OffscreenFramebuffer};
use zax_platform::HostWindow;
use zax_render::scene::{SceneFrame, SceneState};
use zax_render::statistics::RenderStatistics;
use zax_render::target::RenderTarget;
use zax_render::SceneRenderer;

use crate::emulation::host::GameView;
use crate::ui::frontend::ImguiFrontend;

/// The size of a save-state and cover thumbnail.
pub const THUMBNAIL_SIZE: (usize, usize) = (256, 192);

/// The graphics API a run asks for: `--backend`, else `video.backend` (0 OpenGL, 1 Vulkan,
/// 2 DirectX 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    OpenGl,
    Vulkan,
    Dx12,
}

impl Backend {
    /// The backend of a `video.backend` value; anything unknown is OpenGL.
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            1 => Self::Vulkan,
            2 => Self::Dx12,
            _ => Self::OpenGl,
        }
    }

    /// The backend this build can open for the one asked: OpenGL without the `wgpu` feature,
    /// Vulkan for DirectX 12 off Windows. The second value says why it differs, if it does.
    #[must_use]
    pub fn available(self) -> (Self, Option<&'static str>) {
        match self {
            Self::OpenGl => (self, None),
            _ if !cfg!(feature = "wgpu") => (
                Self::OpenGl,
                Some("this build has no Vulkan or DirectX 12 renderer"),
            ),
            Self::Dx12 if !cfg!(windows) => (Self::Vulkan, Some("DirectX 12 is a Windows API")),
            _ => (self, None),
        }
    }

    /// What the window is made with for this backend.
    #[must_use]
    pub const fn window_graphics(self) -> zax_platform::WindowGraphics {
        match self {
            Self::OpenGl => zax_platform::WindowGraphics::Gl,
            #[cfg(feature = "wgpu")]
            Self::Vulkan => {
                zax_platform::WindowGraphics::Wgpu(zax_platform::wgpu_display::GpuApi::Vulkan)
            }
            #[cfg(feature = "wgpu")]
            Self::Dx12 => {
                zax_platform::WindowGraphics::Wgpu(zax_platform::wgpu_display::GpuApi::Dx12)
            }
            #[cfg(not(feature = "wgpu"))]
            Self::Vulkan | Self::Dx12 => zax_platform::WindowGraphics::Gl,
        }
    }
}

/// Lot SBS: how the window shows the two eyes (`video.stereo_output`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StereoLayout {
    /// One picture, the whole width.
    Off,
    /// Each eye squeezed into half the width, drawn at the whole window's size (3D televisions
    /// stretch each half back).
    Half,
    /// Each eye at its own resolution, half the width each (video glasses, headsets).
    Full,
}

impl StereoLayout {
    /// The layout `video.stereo_output` asks for.
    #[must_use]
    pub const fn from_setting(value: i32) -> Self {
        match value {
            1 => Self::Half,
            2 => Self::Full,
            _ => Self::Off,
        }
    }
}

/// Lot SBS: what the window shows of the scene: the layout and the right eye's picture, when one
/// was drawn (without one, both halves show the main picture).
#[derive(Clone, Copy)]
pub struct StereoPicture<'a> {
    pub layout: StereoLayout,
    pub right: Option<&'a SceneView>,
    /// Lot ROB: the width the game keeps on the left of the window, the robot being drawn on
    /// its right (one picture only); `None` for the whole width.
    pub game_width: Option<i32>,
}

/// The layer of the wgpu window that shows `view`, `height` pixels high, `bottom` above the
/// window's bottom, over `columns` of the window (lot SBS; `None` for the whole width).
#[cfg(feature = "wgpu")]
fn scene_layer(
    view: Option<&SceneView>,
    height: u32,
    bottom: u32,
    columns: Option<(u32, u32)>,
) -> Option<zax_platform::wgpu_display::SceneLayer<'_>> {
    match view {
        Some(SceneView::Wgpu(view)) => Some(zax_platform::wgpu_display::SceneLayer {
            view: &view.view,
            texture: &view.texture,
            height,
            bottom,
            columns,
        }),
        _ => None,
    }
}

/// The picture of the scene: the host's view of the game.
pub enum SceneView {
    Gl(OffscreenFramebuffer),
    #[cfg(feature = "wgpu")]
    Wgpu(WgpuView),
}

impl SceneView {
    /// The size of the picture in pixels.
    #[must_use]
    pub fn size(&self) -> (i32, i32) {
        match self {
            Self::Gl(view) => (view.width(), view.height()),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(view) => (
                i32::try_from(view.width).unwrap_or(1),
                i32::try_from(view.height).unwrap_or(1),
            ),
        }
    }

    /// Gives the picture `width` x `height` pixels inside buffers of `capacity` (the OpenGL
    /// picture; the wgpu one is sized exactly).
    ///
    /// # Errors
    ///
    /// The GL framebuffer could not be made again.
    pub fn resize_within(
        &mut self,
        width: i32,
        height: i32,
        capacity: (i32, i32),
    ) -> Result<(), String> {
        match self {
            Self::Gl(view) => view
                .resize_within(width, height, capacity)
                .map_err(|error| error.to_string()),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(view) => {
                view.resize(width, height);
                Ok(())
            }
        }
    }

    /// Gives the picture `width` x `height` pixels (at least 1 x 1).
    ///
    /// # Errors
    ///
    /// The GL framebuffer could not be made again.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), String> {
        match self {
            Self::Gl(view) => view
                .resize(width, height)
                .map_err(|error| error.to_string()),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(view) => {
                view.resize(width, height);
                Ok(())
            }
        }
    }
}

impl SceneView {
    /// The scene picture, scaled to `width` x `height` RGB, rows top to bottom (the MCP
    /// server's screenshot).
    #[must_use]
    pub fn capture_rgb(&mut self, width: u32, height: u32) -> Option<Vec<u8>> {
        match self {
            Self::Gl(view) => {
                view.read_scaled_rgb(i32::try_from(width).ok()?, i32::try_from(height).ok()?)
            }
            #[cfg(feature = "wgpu")]
            Self::Wgpu(view) => Some(view.read_scaled_rgb(width as usize, height as usize)),
        }
    }
}

impl GameView for SceneView {
    fn capture_thumbnail(&mut self) -> Option<Vec<u8>> {
        let (width, height) = THUMBNAIL_SIZE;
        match self {
            Self::Gl(view) => view.read_scaled_rgb(
                i32::try_from(width).unwrap_or(0),
                i32::try_from(height).unwrap_or(0),
            ),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(view) => Some(view.read_scaled_rgb(width, height)),
        }
    }
}

/// The scene picture of the wgpu renderer: an RGBA8 texture, sampled by the window and read
/// back for the thumbnails.
#[cfg(feature = "wgpu")]
pub struct WgpuView {
    device: wgpu::Device,
    queue: wgpu::Queue,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

#[cfg(feature = "wgpu")]
impl WgpuView {
    /// The format the scene renderer resolves into.
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    /// A picture of `width` x `height` on `device`.
    #[must_use]
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, width: i32, height: i32) -> Self {
        let (width, height) = (size(width), size(height));
        let (texture, view) = Self::texture(device, width, height);
        Self {
            device: device.clone(),
            queue: queue.clone(),
            texture,
            view,
            width,
            height,
        }
    }

    fn texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("zax scene picture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    fn resize(&mut self, width: i32, height: i32) {
        let (width, height) = (size(width), size(height));
        if (width, height) == (self.width, self.height) {
            return;
        }
        (self.texture, self.view) = Self::texture(&self.device, width, height);
        (self.width, self.height) = (width, height);
    }

    /// The texture view the window samples.
    #[must_use]
    pub const fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// The picture, nearest-sampled to `width` x `height` RGB, rows top to bottom.
    fn read_scaled_rgb(&self, width: usize, height: usize) -> Vec<u8> {
        let rgba = zax_platform::wgpu_display::read_rgba(
            &self.device,
            &self.queue,
            &self.texture,
            self.width,
            self.height,
        );
        let (source_width, source_height) = (self.width as usize, self.height as usize);
        let mut target = vec![0_u8; width * height * 3];
        for y in 0..height {
            let source_y = (y * source_height / height).min(source_height - 1);
            for x in 0..width {
                let source_x = (x * source_width / width).min(source_width - 1);
                let from = (source_y * source_width + source_x) * 4;
                let to = (y * width + x) * 3;
                target[to..to + 3].copy_from_slice(&rgba[from..from + 3]);
            }
        }
        target
    }
}

#[cfg(feature = "wgpu")]
fn size(value: i32) -> u32 {
    u32::try_from(value).unwrap_or(1).max(1)
}

/// Lot POTATO-GL: the GL renderer's Mega Bezel POTATO look and what became of it.
#[derive(Default)]
pub struct PotatoState {
    chain: Option<zax_platform::gl_potato::PotatoChain>,
    /// Why the chain could not be made or failed: it is not tried again this run.
    failed: Option<String>,
    frame: u64,
    /// Whether this frame's picture is one the POTATO draws (2D head-on, no stereo), as the
    /// view's plan decided: the 3D picture is never put through it.
    active: bool,
}

/// The parameters of the POTATO for Zaxnes (owner, 2026-12-19): no television frame and a very
/// light curvature. The preset's own values hold for every other.
/// The POTATO has no bezel, only its background layer (here a transparent picture), so "no frame"
/// is the picture over nearly the whole height (its 83 % left room for the background; owner,
/// 2026-12-19: the tube's edges stay in sight) with light corners; the curvature is the 2D one,
/// at 30 % of its default on both axes.
const POTATO_HEIGHT_PERCENT: f32 = 97.0;
pub const POTATO_PARAMETERS: [(&str, f32); 5] = [
    ("HSM_NON_INTEGER_SCALE", POTATO_HEIGHT_PERCENT),
    ("HSM_CURVATURE_2D_SCALE_LONG_AXIS", 30.0),
    ("HSM_CURVATURE_2D_SCALE_SHORT_AXIS", 30.0),
    ("HSM_GLOBAL_CORNER_RADIUS", 6.0),
    ("HSM_SCREEN_VIGNETTE_STRENGTH", 25.0),
];

/// The scene renderer of the run.
#[allow(clippy::large_enum_variant)] // One per run, never moved around.
pub enum Graphics {
    Gl {
        gl: Rc<glow::Context>,
        renderer: SceneRenderer,
        /// Lot POTATO-GL: the Mega Bezel POTATO chain, made when `video.potato` turns on.
        potato: std::cell::RefCell<PotatoState>,
    },
    #[cfg(feature = "wgpu")]
    Wgpu(Box<zax_render::wgpu_backend::WgpuSceneRenderer>),
}

impl Graphics {
    /// Whether the scene is drawn by the OpenGL renderer.
    #[must_use]
    pub const fn is_gl(&self) -> bool {
        matches!(self, Self::Gl { .. })
    }

    /// What the last rendered frame cost.
    #[must_use]
    pub fn statistics(&self) -> &RenderStatistics {
        match self {
            Self::Gl { renderer, .. } => renderer.statistics(),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(renderer) => renderer.statistics(),
        }
    }

    /// The bounded diagnostic lines of AMD-051 (REQ-E3D-644, REQ-E3D-646), and nothing on a
    /// frame where the whole scene could be drawn — which is every ordinary frame.
    pub fn take_render_diagnostics(&mut self) -> Vec<String> {
        match self {
            Self::Gl { renderer, .. } => renderer.take_diagnostics(),
            // The backend's own channel. Q-104's subject — the Enhanced style of AMD-055, not
            // rendered here — is answered by RU-7.
            #[cfg(feature = "wgpu")]
            Self::Wgpu(renderer) => renderer.take_diagnostics(),
        }
    }

    /// Hands a 3D object that outstayed the window of REQ-E3D-646 to the line budget the two
    /// requirements of AMD-051 share.
    pub fn report_late_object(&mut self, object: InstanceRef, frames: u32) {
        match self {
            Self::Gl { renderer, .. } => {
                renderer.report_late_object(object.pattern, object.index, frames);
            }
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => {}
        }
    }

    /// Caps the texels the resident object textures may occupy (REQ-E3D-644); `None` leaves the
    /// driver as the only limit, which is the default.
    pub fn set_texture_budget(&mut self, texels: Option<u64>) {
        match self {
            Self::Gl { renderer, .. } => renderer.set_texture_budget(texels),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => {}
        }
    }

    /// Turns the GPU timing on or off; false when the renderer cannot time its work (the wgpu
    /// renderer does not yet).
    pub fn set_gpu_timing(&mut self, enabled: bool) -> bool {
        match self {
            Self::Gl { renderer, .. } => renderer.set_gpu_timing(enabled),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => false,
        }
    }

    /// Lot POTATO-GL: turns the GL renderer's Mega Bezel POTATO on or off (`video.potato`);
    /// nothing on the wgpu renderer, whose slang presets are the real ones. Returns the problem
    /// the first time the chain cannot be made (it is then not tried again this run).
    // Only the GL variant without the wgpu feature (the web build).
    #[allow(irrefutable_let_patterns)]
    pub fn set_potato(&self, on: bool) -> Option<String> {
        let Self::Gl { gl, potato, .. } = self else {
            return None;
        };
        let mut state = potato.borrow_mut();
        if !on {
            state.chain = None;
            return None;
        }
        if state.chain.is_some() || state.failed.is_some() {
            return None;
        }
        match zax_platform::gl_potato::PotatoChain::new(Rc::clone(gl)) {
            Ok(mut chain) => {
                for (name, value) in POTATO_PARAMETERS {
                    chain.set_parameter(name, value);
                }
                // Tuning aid: `ZAXNES_POTATO_PARAMS="NAME=value;..."` overrides any parameter.
                if let Ok(list) = std::env::var("ZAXNES_POTATO_PARAMS") {
                    for item in list.split(';') {
                        if let Some((name, value)) = item.split_once('=') {
                            if let Ok(value) = value.trim().parse::<f32>() {
                                chain.set_parameter(name.trim(), value);
                            }
                        }
                    }
                }
                state.chain = Some(chain);
                None
            }
            Err(error) => {
                state.failed = Some(error.clone());
                Some(error)
            }
        }
    }

    /// Lot POTATO-GL: whether the next pictures go through the POTATO (the view's plan: 2D
    /// head-on, no stereo); the chain is kept either way.
    // Only the GL variant without the wgpu feature (the web build).
    #[allow(irrefutable_let_patterns)]
    pub fn set_potato_active(&self, active: bool) {
        if let Self::Gl { potato, .. } = self {
            potato.borrow_mut().active = active;
        }
    }

    /// Lot POTATO-GL: the shape of the picture the POTATO shows, its width over its height
    /// (owner, 2026-12-19: a widescreen game keeps its width, not the preset's 4:3).
    /// A picture wider than the window's `viewport_aspect` (width over height), as a widescreen
    /// game draws it on purpose, is cut on both sides to the window's shape, as the plain
    /// picture is: the tube keeps its edges in sight (owner, 2026-12-19).
    // Only the GL variant without the wgpu feature (the web build).
    #[allow(irrefutable_let_patterns)]
    pub fn set_potato_aspect(&self, aspect: f32, viewport_aspect: f32) {
        if let Self::Gl { potato, .. } = self {
            if let Some(chain) = potato.borrow_mut().chain.as_mut() {
                let shown = aspect.min(viewport_aspect);
                let side = 50.0 * (1.0 - shown / aspect);
                chain.set_parameter("HSM_ASPECT_RATIO_EXPLICIT", shown);
                chain.set_parameter("HSM_CROP_PERCENT_LEFT", side);
                chain.set_parameter("HSM_CROP_PERCENT_RIGHT", side);
            }
        }
    }

    /// Whether the POTATO draws the picture (the GL renderer, `video.potato` on, the chain made).
    #[must_use]
    pub fn potato_on(&self) -> bool {
        match self {
            Self::Gl { potato, .. } => potato.borrow().chain.is_some(),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => false,
        }
    }

    /// Lot SBS: a second picture of the scene like `like`, `width` x `height`, for the right
    /// eye; `None` when it cannot be made.
    #[must_use]
    pub fn new_view(&self, like: &SceneView, width: i32, height: i32) -> Option<SceneView> {
        match (self, like) {
            (Self::Gl { gl, .. }, _) => OffscreenFramebuffer::new(Rc::clone(gl), width, height)
                .ok()
                .map(SceneView::Gl),
            #[cfg(feature = "wgpu")]
            (Self::Wgpu(_), SceneView::Wgpu(like)) => Some(SceneView::Wgpu(WgpuView::new(
                &like.device,
                &like.queue,
                width,
                height,
            ))),
            #[cfg(feature = "wgpu")]
            (Self::Wgpu(_), _) => None,
        }
    }

    /// Draws `frame` with `scene` into `view`.
    ///
    /// # Errors
    ///
    /// The renderer failed, or the view is not the renderer's kind.
    pub fn render(
        &mut self,
        view: &SceneView,
        scene: &SceneState,
        frame: &SceneFrame<'_>,
    ) -> Result<(), String> {
        match (self, view) {
            (Self::Gl { renderer, .. }, SceneView::Gl(view)) => {
                let target = RenderTarget {
                    framebuffer: view.handle(),
                    width: view.width(),
                    height: view.height(),
                };
                // The renderer's own buffers keep the room the picture has.
                let (room_width, room_height) = view.capacity();
                renderer.reserve_target(room_width, room_height);
                renderer
                    .render(&target, scene, frame)
                    .map_err(|error| error.to_string())
            }
            #[cfg(feature = "wgpu")]
            (Self::Wgpu(renderer), SceneView::Wgpu(view)) => renderer
                .render(
                    zax_render::wgpu_backend::WgpuTarget {
                        view: &view.view,
                        width: view.width,
                        height: view.height,
                    },
                    scene,
                    frame,
                )
                .map_err(|error| error.to_string()),
            #[cfg(feature = "wgpu")]
            _ => Err("the scene view does not belong to the renderer".to_owned()),
        }
    }

    /// Puts the frame on the window: the scene picture `view` (when there is one) under the
    /// menu bar, `view_height` pixels high and `view_bottom` above the window's bottom (the
    /// touch pad's band in portrait), then the interface [`ImguiFrontend::build`] built.
    pub fn draw_window(
        &self,
        window: &mut HostWindow,
        view: Option<&SceneView>,
        ui: &mut ImguiFrontend,
        (width, height): (i32, i32),
        (view_height, view_bottom): (i32, i32),
        stereo: StereoPicture<'_>,
    ) {
        match self {
            Self::Gl { gl, potato, .. } => {
                framebuffer::begin_window_pass(gl, width, height);
                // Lot POTATO-GL: the chain draws the picture into the scene's rectangle; a
                // failure drops it for the run and the picture is copied as before.
                let drawn = match (view, stereo.layout) {
                    (Some(SceneView::Gl(view)), StereoLayout::Off) if potato.borrow().active => {
                        let mut state = potato.borrow_mut();
                        let frame = state.frame;
                        state.frame = frame.wrapping_add(1);
                        let game = stereo.game_width.unwrap_or(width);
                        match (state.chain.as_mut(), view.color_texture()) {
                            (Some(chain), Some(texture)) => {
                                match chain.draw(
                                    texture,
                                    (view.width(), view.height()),
                                    (0, view_bottom, game, view_height),
                                    frame,
                                ) {
                                    Ok(()) => true,
                                    Err(error) => {
                                        state.chain = None;
                                        state.failed = Some(error);
                                        false
                                    }
                                }
                            }
                            _ => false,
                        }
                    }
                    _ => false,
                };
                if drawn {
                    ui.render();
                    return;
                }
                if let Some(SceneView::Gl(view)) = view {
                    if let (StereoLayout::Off, Some(game)) = (stereo.layout, stereo.game_width) {
                        view.blit_into_window(0, view_bottom, game, view_height);
                    } else if stereo.layout == StereoLayout::Off {
                        view.blit_to_default_framebuffer(width, view_height, view_bottom);
                    } else {
                        // Lot SBS: the left eye in the left half, the right eye in the right one.
                        let half = width / 2;
                        view.blit_into_window(0, view_bottom, half, view_height);
                        let right = match stereo.right {
                            Some(SceneView::Gl(right)) => right,
                            _ => view,
                        };
                        right.blit_into_window(half, view_bottom, width - half, view_height);
                    }
                }
                ui.render();
            }
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => {
                let (layer_height, bottom) =
                    (size(view_height), u32::try_from(view_bottom).unwrap_or(0));
                let layer = |view, columns| scene_layer(view, layer_height, bottom, columns);
                // Lot SBS: the left eye in the left half, the right eye in the right one.
                let (left, right) = if stereo.layout == StereoLayout::Off {
                    (
                        layer(view, stereo.game_width.map(|game| (0, size(game)))),
                        None,
                    )
                } else {
                    let half = size(width) / 2;
                    (
                        layer(view, Some((0, half))),
                        layer(stereo.right.or(view), Some((half, size(width) - half))),
                    )
                };
                if let Some(display) = window.wgpu_mut() {
                    display.update_pictures(&ui.take_picture_updates());
                    display.draw_split(
                        (size(width), size(height)),
                        (left, right),
                        Some(ui.draw_data()),
                        stereo.layout != StereoLayout::Off,
                    );
                }
            }
        }
        #[cfg(not(feature = "wgpu"))]
        let _ = window;
    }

    /// Writes the window's picture to `path` as a PNG (the command-line captures).
    pub fn capture_window(&self, window: &HostWindow, width: i32, height: i32, path: &Path) {
        let rgb = match self {
            Self::Gl { gl, .. } => Some(framebuffer::read_window_rgb(gl, width, height)),
            #[cfg(feature = "wgpu")]
            Self::Wgpu(_) => window
                .wgpu()
                .and_then(zax_platform::wgpu_display::WgpuDisplay::read_rgb),
        };
        #[cfg(not(feature = "wgpu"))]
        let _ = window;
        let Some(rgb) = rgb else {
            log("the window cannot be read back: no capture");
            return;
        };
        let encoded = zax_render::assets::png_image::encode_rgb(
            u32::try_from(width).unwrap_or(0),
            u32::try_from(height).unwrap_or(0),
            &rgb,
        );
        match encoded {
            Ok(png) => match std::fs::write(path, png) {
                Ok(()) => log(&format!("captured {}", path.display())),
                Err(error) => log(&format!("the capture could not be written: {error}")),
            },
            Err(error) => log(&format!("the capture could not be encoded: {error}")),
        }
    }
}

fn log(message: &str) {
    crate::app_log::line(&format!("Zaxnes: {message}"));
}
