//! The window drawn through wgpu (feature `wgpu`, desktop only), the twin of the GL default
//! framebuffer: a surface on the window, the picture of the scene stretched under the menu bar
//! with bilinear filtering (REQ-SCN-063, as the GL blit), the Dear `ImGui` interface over it,
//! and the present that the GL swap was. The surface is non-sRGB, as the GL window: the scene
//! picture already holds sRGB values and the interface colours are written as they are.

use std::collections::HashMap;
use std::mem::size_of;

use imgui::{DrawCmd, DrawCmdParams, DrawData, DrawVert, FontAtlas, TextureId};

use crate::ui_image::{PictureUpdate, FONT_TEXTURE_ID};
use crate::PlatformError;

/// The graphics API wgpu draws through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuApi {
    Vulkan,
    Dx12,
}

impl GpuApi {
    const fn backends(self) -> wgpu::Backends {
        match self {
            // macOS: Metal, the one modern API there (no Vulkan without MoltenVK).
            #[cfg(target_os = "macos")]
            Self::Vulkan => wgpu::Backends::METAL,
            #[cfg(not(target_os = "macos"))]
            Self::Vulkan => wgpu::Backends::VULKAN,
            Self::Dx12 => wgpu::Backends::DX12,
        }
    }

    /// The instance flags of the build, but on Vulkan without the check wgpu runs on every
    /// indirect draw: the renderer writes the arguments from the meshes it binds, and Vulkan
    /// takes them as they are. DirectX 12 keeps it, as wgpu rewrites the arguments there.
    fn instance_flags(self) -> wgpu::InstanceFlags {
        match self {
            Self::Vulkan => {
                wgpu::InstanceFlags::default() - wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL
            }
            Self::Dx12 => wgpu::InstanceFlags::default(),
        }
    }
}

/// The features the scene renderer's batched draws need (`zax_render`'s `BATCHING_FEATURES`),
/// asked for whenever the adapter has them.
const BATCHING_FEATURES: wgpu::Features = wgpu::Features::INDIRECT_FIRST_INSTANCE
    .union(wgpu::Features::TEXTURE_BINDING_ARRAY)
    .union(wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING)
    .union(wgpu::Features::PARTIALLY_BOUND_BINDING_ARRAY);

/// The scene picture and the height of the window it fills, from the bottom up (the menu bar
/// keeps the rest).
/// What the slang shaders use when the GPU has it: presets such as Mega Bezel filter 32-bit
/// float pictures.
#[cfg(feature = "shaders")]
const SHADER_FEATURES: wgpu::Features = wgpu::Features::FLOAT32_FILTERABLE;
#[cfg(not(feature = "shaders"))]
const SHADER_FEATURES: wgpu::Features = wgpu::Features::empty();

/// [`SHADER_FEATURES`], less `FLOAT32_FILTERABLE` with `ZAXNES_WGPU_NO_FLOAT32_FILTER=1` (to see on
/// a desktop GPU what a mobile one without it, such as the Adreno 6xx, gets).
fn shader_features() -> wgpu::Features {
    if std::env::var_os("ZAXNES_WGPU_NO_FLOAT32_FILTER").is_some_and(|value| value == "1") {
        SHADER_FEATURES - wgpu::Features::FLOAT32_FILTERABLE
    } else {
        SHADER_FEATURES
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SceneLayer<'a> {
    pub view: &'a wgpu::TextureView,
    /// The texture of `view`, which the slang shaders read.
    pub texture: &'a wgpu::Texture,
    pub height: u32,
    /// The pixels between the scene's bottom and the window's (the touch pad's band in
    /// portrait); 0 puts the scene at the bottom.
    pub bottom: u32,
    /// Lot SBS: the columns of the window the picture covers, `(left, width)`; `None` for the
    /// whole width.
    pub columns: Option<(u32, u32)>,
}

/// The surface, the device and what draws the window.
pub struct WgpuDisplay {
    // Field order is drop order: everything made on the device goes before the surface.
    compositor: Compositor,
    interface: InterfaceRenderer,
    /// The slang preset filtering the scene picture.
    #[cfg(feature = "shaders")]
    shaders: crate::slang_chain::SlangShaders,
    /// The picture the preset drew at a share of the window (`video.shader_resolution`).
    #[cfg_attr(not(feature = "shaders"), allow(dead_code))]
    reduced: Reduced,
    /// Lot SBS: the right eye's own slang chain (a preset may keep pictures from frame to
    /// frame), made when a right eye is first drawn through a preset.
    #[cfg(feature = "shaders")]
    shaders_right: Option<crate::slang_chain::SlangShaders>,
    /// Lot SBS: the picture each eye's preset drew, composed into its half of the window.
    #[cfg_attr(not(feature = "shaders"), allow(dead_code))]
    eye_targets: [Option<(wgpu::Texture, wgpu::TextureView)>; 2],
    pending: Option<wgpu::SurfaceTexture>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    present_modes: Vec<wgpu::PresentMode>,
    can_copy: bool,
    /// The names of the adapters that can draw on the window, for the log.
    adapters: Vec<String>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter: wgpu::Adapter,
}

impl WgpuDisplay {
    /// Makes the surface on `window` and the device for `api`.
    ///
    /// # Safety
    ///
    /// The display must be dropped before `window` (the surface holds its handle).
    ///
    /// # Errors
    ///
    /// When the surface, the adapter or the device cannot be made.
    pub(crate) unsafe fn new(
        window: &sdl2::video::Window,
        api: GpuApi,
        vsync: bool,
    ) -> Result<Self, PlatformError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: api.backends(),
            flags: api.instance_flags(),
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        // SAFETY: the handles are read from a live window; the caller keeps it alive for as
        // long as the display lives.
        let target = unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(window, window) }
            .map_err(|error| PlatformError::new(format!("no window handle: {error}")))?;
        // SAFETY: the caller keeps the window alive for as long as the display (and so the
        // surface) lives.
        let surface = unsafe { instance.create_surface_unsafe(target) }
            .map_err(|error| PlatformError::new(format!("no {api:?} surface: {error}")))?;
        // The adapter the system prefers for a high-performance program, unless `ZAXNES_GPU`
        // names another (a part of its name, as the log lists them).
        let candidates: Vec<wgpu::Adapter> =
            pollster::block_on(instance.enumerate_adapters(api.backends()))
                .into_iter()
                .filter(|adapter| adapter.is_surface_supported(&surface))
                .collect();
        let mut names: Vec<String> = Vec::new();
        for adapter in &candidates {
            // DirectX 12 lists an adapter once per output: each name is said once.
            let name = adapter.get_info().name;
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let wanted = std::env::var("ZAXNES_GPU")
            .ok()
            .map(|name| name.to_lowercase())
            .filter(|name| !name.is_empty());
        let chosen = wanted.as_deref().and_then(|wanted| {
            candidates
                .into_iter()
                .find(|adapter| adapter.get_info().name.to_lowercase().contains(wanted))
        });
        let adapter = match chosen {
            Some(adapter) => adapter,
            None => pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            }))
            .map_err(|error| PlatformError::new(format!("no {api:?} adapter: {error}")))?,
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("zax display"),
            required_features: adapter.features()
                & (wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
                    | BATCHING_FEATURES
                    | shader_features()),
            required_limits: wgpu::Limits {
                max_binding_array_elements_per_shader_stage:
                    adapter.limits().max_binding_array_elements_per_shader_stage,
                ..wgpu::Limits::default().using_resolution(adapter.limits())
            },
            ..wgpu::DeviceDescriptor::default()
        }))
        .map_err(|error| PlatformError::new(format!("no {api:?} device: {error}")))?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ]
        .into_iter()
        .find(|format| capabilities.formats.contains(format))
        .or_else(|| capabilities.formats.first().copied())
        .ok_or_else(|| PlatformError::new("the surface offers no format"))?;
        let can_copy = capabilities.usages.contains(wgpu::TextureUsages::COPY_SRC);
        let (width, height) = window.drawable_size();
        let mut config = wgpu::SurfaceConfiguration {
            usage: if can_copy {
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC
            } else {
                wgpu::TextureUsages::RENDER_ATTACHMENT
            },
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: Vec::new(),
        };
        config.present_mode = present_mode(&capabilities.present_modes, vsync);
        surface.configure(&device, &config);

        #[cfg(feature = "shaders")]
        let shaders = crate::slang_chain::SlangShaders::new(&device, &queue, &adapter);
        Ok(Self {
            compositor: Compositor::new(&device, format),
            interface: InterfaceRenderer::new(&device, format),
            #[cfg(feature = "shaders")]
            shaders,
            reduced: Reduced::default(),
            #[cfg(feature = "shaders")]
            shaders_right: None,
            eye_targets: [None, None],
            pending: None,
            surface,
            config,
            present_modes: capabilities.present_modes,
            can_copy,
            adapters: names,
            device,
            queue,
            adapter,
        })
    }

    /// The device the scene renderer draws with.
    #[must_use]
    pub const fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// The queue the scene renderer submits to.
    #[must_use]
    pub const fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// The adapter, for the sample counts the scene renderer can use.
    #[must_use]
    pub const fn adapter(&self) -> &wgpu::Adapter {
        &self.adapter
    }

    /// One line for the start-up log: the API, the adapter, the driver, the surface, and the
    /// adapters `ZAXNES_GPU` can pick from.
    #[must_use]
    pub fn report(&self) -> String {
        let info = self.adapter.get_info();
        #[cfg(feature = "shaders")]
        let shader = match self.shaders.status() {
            crate::slang_chain::ShaderStatus::Active(preset) => {
                format!("; slang preset {}", preset.display())
            }
            crate::slang_chain::ShaderStatus::Compiling(preset) => {
                format!("; slang preset {} compiling", preset.display())
            }
            crate::slang_chain::ShaderStatus::Refused(_, problem) => {
                format!("; slang preset refused: {problem}")
            }
            crate::slang_chain::ShaderStatus::None => String::new(),
        };
        #[cfg(not(feature = "shaders"))]
        let shader = String::new();
        let line = format!(
            "wgpu {:?} on '{}' ({:?}, driver '{} {}'), surface {:?} {:?}; adapters: {} \
             (ZAXNES_GPU=<part of a name> picks one)",
            info.backend,
            info.name,
            info.device_type,
            info.driver,
            info.driver_info,
            self.config.format,
            self.config.present_mode,
            self.adapters.join(", ")
        );
        line + shader.as_str()
    }

    /// The width over the height the scene has to be drawn at for the slang preset in use, none
    /// for the window's.
    #[must_use]
    pub fn shader_scene_aspect(&self) -> Option<f32> {
        #[cfg(feature = "shaders")]
        {
            self.shaders.scene_aspect()
        }
        #[cfg(not(feature = "shaders"))]
        {
            None
        }
    }

    /// The lines the scene has to be drawn at for the slang preset in use: none without one,
    /// 0 for the window's own.
    #[must_use]
    pub fn shader_lines(&self) -> Option<u32> {
        #[cfg(feature = "shaders")]
        {
            self.shaders.lines()
        }
        #[cfg(not(feature = "shaders"))]
        {
            None
        }
    }

    /// The slang shaders, which the application asks for the preset of the display mode.
    #[cfg(feature = "shaders")]
    pub const fn shaders_mut(&mut self) -> &mut crate::slang_chain::SlangShaders {
        &mut self.shaders
    }

    /// The slang shaders, for their status.
    #[cfg(feature = "shaders")]
    #[must_use]
    pub const fn shaders(&self) -> &crate::slang_chain::SlangShaders {
        &self.shaders
    }

    /// The renderer name the statistics show.
    #[must_use]
    pub fn adapter_name(&self) -> String {
        let info = self.adapter.get_info();
        format!("{} ({:?})", info.name, info.backend)
    }

    /// Presents with vsync or without (the swap interval of the GL window).
    pub(crate) fn set_vsync(&mut self, vsync: bool) {
        let mode = present_mode(&self.present_modes, vsync);
        if mode != self.config.present_mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Uploads the font atlas of the interface and gives it its texture id.
    pub fn upload_fonts(&mut self, fonts: &mut FontAtlas) {
        self.interface
            .upload_fonts(&self.device, &self.queue, fonts);
    }

    /// Applies the changes of the interface's pictures (`ui_image`).
    pub fn update_pictures(&mut self, updates: &[PictureUpdate]) {
        self.interface
            .update_pictures(&self.device, &self.queue, updates);
    }

    /// Draws a frame of `width` x `height` pixels: black, the scene layer if there is one, then
    /// the interface. The frame is presented by [`Self::present`].
    pub fn draw(
        &mut self,
        (width, height): (u32, u32),
        scene: Option<SceneLayer<'_>>,
        interface: Option<&DrawData>,
    ) {
        self.draw_split((width, height), (scene, None), interface, false);
    }

    /// Lot SBS: [`Self::draw`] with the right eye's picture in `right`; each layer then says
    /// which columns of the window it covers, and each eye goes through its own slang chain.
    pub fn draw_eyes(
        &mut self,
        (width, height): (u32, u32),
        scene: Option<SceneLayer<'_>>,
        right: Option<SceneLayer<'_>>,
        interface: Option<&DrawData>,
    ) {
        self.draw_split((width, height), (scene, right), interface, false);
    }

    /// Lot SBS: [`Self::draw_eyes`], with the interface drawn once in each half of the window
    /// when `split_interface` (the side by side outputs).
    pub fn draw_split(
        &mut self,
        (width, height): (u32, u32),
        (scene, right): (Option<SceneLayer<'_>>, Option<SceneLayer<'_>>),
        interface: Option<&DrawData>,
        split_interface: bool,
    ) {
        let (width, height) = (width.max(1), height.max(1));
        if (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
        let Some(frame) = self.acquire() else {
            return;
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("zax window"),
            });
        if let Some(interface) = interface {
            self.interface.prepare(&self.device, &self.queue, interface);
        }
        // Lot SBS: two eyes are each filtered into a picture of their own, then composed.
        let mut eye_commands = Vec::new();
        let mut eyes_filtered = [false; 2];
        if let (Some(left), Some(right)) = (scene, right) {
            for (index, layer) in [left, right].into_iter().enumerate() {
                if let Some(commands) = self.filter_eye(index, layer) {
                    eye_commands.push(commands);
                    eyes_filtered[index] = true;
                }
            }
        }
        // The slang shaders draw the scene picture themselves (clearing the window to black),
        // before the window pass; the interface then goes over them unfiltered.
        let filtered = if right.is_some() {
            None
        } else {
            scene.and_then(|scene| self.filter_scene(&view, scene, (width, height)))
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("zax window"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if filtered.is_some() && self.reduced_layer(height).is_none() {
                            wgpu::LoadOp::Load
                        } else {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (Some(left), Some(right)) = (scene, right) {
                for (index, layer) in [left, right].into_iter().enumerate() {
                    let drawn = match &self.eye_targets[index] {
                        Some((texture, view)) if eyes_filtered[index] => SceneLayer {
                            view,
                            texture,
                            ..layer
                        },
                        _ => layer,
                    };
                    self.compositor
                        .draw(&self.device, &mut pass, drawn, (width, height));
                }
            } else if let Some(scene) = scene.filter(|_| filtered.is_none()) {
                self.compositor
                    .draw(&self.device, &mut pass, scene, (width, height));
            } else if let Some(reduced) = self.reduced_layer(height) {
                // The preset's picture at a share of the window, stretched over it.
                self.compositor
                    .draw(&self.device, &mut pass, reduced, (width, height));
            }
            if let Some(interface) = interface {
                if split_interface {
                    let half = width / 2;
                    for columns in [(0, half), (half, width - half)] {
                        self.interface
                            .draw(&mut pass, interface, (width, height), Some(columns));
                    }
                } else {
                    self.interface
                        .draw(&mut pass, interface, (width, height), None);
                }
            }
        }
        // The shader passes write the window before the window pass loads it.
        self.queue.submit(
            eye_commands
                .into_iter()
                .chain(filtered)
                .chain([encoder.finish()]),
        );
        self.pending = Some(frame);
    }

    /// The commands drawing `scene` through the slang preset onto `view`, the scene rectangle
    /// at the bottom of the window: none without a preset or when it failed (the problem is
    /// kept for the log and the preset dropped), and the compositor draws the picture instead.
    #[cfg(feature = "shaders")]
    fn filter_scene(
        &mut self,
        view: &wgpu::TextureView,
        scene: SceneLayer<'_>,
        (width, height): (u32, u32),
    ) -> Option<wgpu::CommandBuffer> {
        // At a share of the window: the preset draws a smaller picture, stretched over the
        // window by the window pass (`video.shader_resolution`).
        let share = self.shaders.resolution();
        self.reduced.drawn = share < 1.0;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )] // Window sizes.
        let (width, height, scene_height) = if self.reduced.drawn {
            let scale = |value: u32| ((value as f32 * share).round() as u32).max(1);
            (scale(width), scale(height), scale(scene.height))
        } else {
            (width, height, scene.height)
        };
        let reduced_view = if self.reduced.drawn {
            let fits = self.reduced.target.as_ref().is_some_and(|(texture, _)| {
                (texture.width(), texture.height()) == (width, height)
                    && texture.format() == self.config.format
            });
            if !fits {
                let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("zax slang reduced"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.config.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                self.reduced.target = Some((texture, view));
            }
            self.reduced.target.as_ref().map(|(_, view)| view.clone())
        } else {
            None
        };
        let view = reduced_view.as_ref().unwrap_or(view);
        let layer = scene_height.clamp(1, height);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )] // Window sizes.
        let bottom = if self.reduced.drawn {
            (scene.bottom as f32 * share).round() as u32
        } else {
            scene.bottom
        }
        .min(height - layer);
        // The picture's rectangle, centred in the scene's: the final pass clears the rest.
        let rectangle = match self.shaders.picture_aspect() {
            Some(aspect) if aspect.is_finite() && aspect > 0.0 => {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    clippy::cast_precision_loss
                )] // Window sizes.
                let inner = ((layer as f32 * aspect).round() as u32).clamp(1, width);
                ((width - inner) / 2, height - layer - bottom, inner, layer)
            }
            _ => (0, height - layer - bottom, width, layer),
        };
        self.shaders.record(
            scene.texture,
            view,
            self.config.format,
            rectangle,
            (width, height),
        )
    }

    /// Lot SBS: the commands drawing eye `index`'s `layer` through its own slang chain into a
    /// picture of the layer's size; none without a preset (the compositor then draws the layer).
    #[cfg(feature = "shaders")]
    fn filter_eye(&mut self, index: usize, layer: SceneLayer<'_>) -> Option<wgpu::CommandBuffer> {
        let wanted = self.shaders.wanted().cloned();
        let frame = self.shaders.frame();
        let shaders = if index == 0 {
            &mut self.shaders
        } else {
            let right = self.shaders_right.get_or_insert_with(|| {
                crate::slang_chain::SlangShaders::new(&self.device, &self.queue, &self.adapter)
            });
            right.request(wanted.as_ref());
            let _ = right.update(frame);
            right
        };
        wanted.as_ref()?;
        // The eye's picture keeps the scene picture's proportions at the layer's height: a whole
        // 16:9 picture in Half SBS, which the compositor then squeezes into its half (a bezel
        // preset draws its television for the picture the eye really gets), half the width in
        // Full SBS.
        let height = layer.height.max(1);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )] // Window sizes.
        let width = ((height as f32 * layer.texture.width() as f32
            / layer.texture.height().max(1) as f32)
            .round() as u32)
            .max(1);
        let fits = self.eye_targets[index]
            .as_ref()
            .is_some_and(|(texture, _)| {
                (texture.width(), texture.height()) == (width, height)
                    && texture.format() == self.config.format
            });
        if !fits {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("zax slang eye"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.eye_targets[index] = Some((texture, view));
        }
        let (_, view) = self.eye_targets[index].as_ref()?;
        // The picture's rectangle, centred in the eye's, as for the whole window.
        let rectangle = match shaders.picture_aspect() {
            Some(aspect) if aspect.is_finite() && aspect > 0.0 => {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    clippy::cast_precision_loss
                )] // Window sizes.
                let inner = ((height as f32 * aspect).round() as u32).clamp(1, width);
                ((width - inner) / 2, 0, inner, height)
            }
            _ => (0, 0, width, height),
        };
        shaders.record(
            layer.texture,
            view,
            self.config.format,
            rectangle,
            (width, height),
        )
    }

    #[cfg(not(feature = "shaders"))]
    #[allow(clippy::unused_self)]
    const fn filter_eye(
        &self,
        _index: usize,
        _layer: SceneLayer<'_>,
    ) -> Option<wgpu::CommandBuffer> {
        None
    }

    /// The picture the preset drew at a share of the window this frame, to stretch over its
    /// `height` pixels; none when it drew on the window itself.
    #[cfg(feature = "shaders")]
    fn reduced_layer(&self, height: u32) -> Option<SceneLayer<'_>> {
        let (texture, view) = self
            .reduced
            .target
            .as_ref()
            .filter(|_| self.reduced.drawn)?;
        Some(SceneLayer {
            view,
            texture,
            height,
            bottom: 0,
            columns: None,
        })
    }

    #[cfg(not(feature = "shaders"))]
    #[allow(clippy::unused_self)]
    const fn reduced_layer(&self, _height: u32) -> Option<SceneLayer<'_>> {
        None
    }

    #[cfg(not(feature = "shaders"))]
    #[allow(clippy::unused_self)]
    const fn filter_scene(
        &self,
        _view: &wgpu::TextureView,
        _scene: SceneLayer<'_>,
        _size: (u32, u32),
    ) -> Option<wgpu::CommandBuffer> {
        None
    }

    /// Presents the frame [`Self::draw`] drew.
    pub fn present(&mut self) {
        if let Some(frame) = self.pending.take() {
            self.queue.present(frame);
        }
    }

    /// The frame [`Self::draw`] drew, as RGB rows top to bottom (the command-line captures), or
    /// `None` when the surface cannot be read.
    #[must_use]
    pub fn read_rgb(&self) -> Option<Vec<u8>> {
        let frame = self.pending.as_ref().filter(|_| self.can_copy)?;
        let (width, height) = (self.config.width, self.config.height);
        let rgba = read_rgba(&self.device, &self.queue, &frame.texture, width, height);
        let bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        Some(
            rgba.chunks_exact(4)
                .flat_map(|pixel| {
                    if bgra {
                        [pixel[2], pixel[1], pixel[0]]
                    } else {
                        [pixel[0], pixel[1], pixel[2]]
                    }
                })
                .collect(),
        )
    }

    /// The next surface texture, configured again once if the surface went out of date; `None`
    /// skips the frame.
    fn acquire(&mut self) -> Option<wgpu::SurfaceTexture> {
        self.pending = None;
        for _ in 0..2 {
            match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => return Some(frame),
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    self.surface.configure(&self.device, &self.config);
                }
                _ => return None,
            }
        }
        None
    }
}

/// Fifo with vsync; without, the first of Immediate and Mailbox the surface offers.
fn present_mode(available: &[wgpu::PresentMode], vsync: bool) -> wgpu::PresentMode {
    if vsync {
        return wgpu::PresentMode::Fifo;
    }
    [wgpu::PresentMode::Immediate, wgpu::PresentMode::Mailbox]
        .into_iter()
        .find(|mode| available.contains(mode))
        .unwrap_or(wgpu::PresentMode::Fifo)
}

/// Reads the whole of `texture` (4 bytes a texel) back as rows top to bottom.
#[must_use]
pub fn read_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let row = width * 4;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("zax readback"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("zax readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    // The wait above completed the mapping; were it refused all the same, a black picture of the
    // right size beats a panic.
    let Ok(mapped) = slice.get_mapped_range() else {
        return vec![0; (row * height) as usize];
    };
    let mut pixels = Vec::with_capacity((row * height) as usize);
    for line in mapped.chunks_exact(padded as usize) {
        pixels.extend_from_slice(&line[..row as usize]);
    }
    drop(mapped);
    buffer.unmap();
    pixels
}

// --------------------------------------------------------------------- compositor

const COMPOSITE: &str = "
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> Out {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: Out;
    out.position = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    // The picture's first row is its top.
    out.uv = vec2<f32>(corner.x, 1.0 - corner.y);
    return out;
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    return textureSample(picture, picture_sampler, in.uv);
}
";

/// The picture a slang preset drew at a share of the window, and whether this frame's is in it.
#[derive(Default)]
#[cfg_attr(not(feature = "shaders"), allow(dead_code))]
struct Reduced {
    target: Option<(wgpu::Texture, wgpu::TextureView)>,
    drawn: bool,
}

/// Stretches the scene picture over its part of the window, filtered bilinearly.
struct Compositor {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

impl Compositor {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("zax composite"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("zax composite"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("zax composite"),
            source: wgpu::ShaderSource::Wgsl(COMPOSITE.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zax composite"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("zax composite"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        Self {
            pipeline,
            layout,
            sampler,
        }
    }

    #[allow(clippy::cast_precision_loss)] // Window sizes are far below 2^24.
    fn draw(
        &self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        scene: SceneLayer<'_>,
        (width, height): (u32, u32),
    ) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("zax composite"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(scene.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let layer = scene.height.clamp(1, height);
        let bottom = scene.bottom.min(height - layer);
        let (left, columns) = scene.columns.unwrap_or((0, width));
        let left = left.min(width - 1);
        pass.set_viewport(
            left as f32,
            (height - layer - bottom) as f32,
            columns.clamp(1, width - left) as f32,
            layer as f32,
            0.0,
            1.0,
        );
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
    }
}

// --------------------------------------------------------------------- interface

const INTERFACE: &str = "
struct Projection {
    matrix: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> projection: Projection;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> Out {
    var out: Out;
    out.position = projection.matrix * vec4<f32>(position, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: Out) -> @location(0) vec4<f32> {
    return in.color * textureSample(atlas, atlas_sampler, in.uv);
}
";

/// Draws the Dear `ImGui` draw data (the GL `ImguiRenderer` of this crate, through wgpu).
struct InterfaceRenderer {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    projection: wgpu::Buffer,
    sampler: wgpu::Sampler,
    group: Option<wgpu::BindGroup>,
    /// The bind groups of the interface's pictures, by texture id.
    pictures: HashMap<usize, wgpu::BindGroup>,
    vertices: Option<wgpu::Buffer>,
    indices: Option<wgpu::Buffer>,
    vertex_data: Vec<u8>,
    index_data: Vec<u8>,
}

impl InterfaceRenderer {
    #[allow(clippy::too_many_lines)] // The layout, the shader and the pipeline, made once.
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("zax interface"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("zax interface"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("zax interface"),
            source: wgpu::ShaderSource::Wgsl(INTERFACE.into()),
        });
        let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zax interface"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<DrawVert>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // As the GL renderer: alpha blending on the colour, the separate factors
                    // on the alpha.
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            layout,
            projection: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("zax interface projection"),
                size: 64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("zax interface"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..wgpu::SamplerDescriptor::default()
            }),
            group: None,
            pictures: HashMap::new(),
            vertices: None,
            indices: None,
            vertex_data: Vec::new(),
            index_data: Vec::new(),
        }
    }

    fn upload_fonts(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, fonts: &mut FontAtlas) {
        let atlas = fonts.build_rgba32_texture();
        self.group =
            Some(self.texture_group(device, queue, (atlas.width, atlas.height), atlas.data));
        fonts.tex_id = TextureId::new(FONT_TEXTURE_ID);
    }

    /// Applies the changes of the interface's pictures; a picture whose pixels do not fill its
    /// size is left out.
    fn update_pictures(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        updates: &[PictureUpdate],
    ) {
        for update in updates {
            self.pictures.remove(&update.id);
            if let Some(picture) = update.picture.as_ref().filter(|picture| picture.is_whole()) {
                let group = self.texture_group(
                    device,
                    queue,
                    (picture.width, picture.height),
                    &picture.rgba,
                );
                self.pictures.insert(update.id, group);
            }
        }
    }

    /// A texture of `width` x `height` RGBA `pixels` and the bind group that draws with it.
    fn texture_group(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (width, height): (u32, u32),
        pixels: &[u8],
    ) -> wgpu::BindGroup {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("zax interface texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            size,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("zax interface"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.projection.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    /// The bind group of the texture id `id`: the font atlas, or one of the pictures.
    fn group_of(&self, id: usize) -> Option<&wgpu::BindGroup> {
        if id == FONT_TEXTURE_ID {
            self.group.as_ref()
        } else {
            self.pictures.get(&id)
        }
    }

    /// Uploads the projection and every list's vertices and indices, one after the other.
    fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &DrawData) {
        let [left, top] = data.display_pos;
        let [right, bottom] = [left + data.display_size[0], top + data.display_size[1]];
        let projection: [f32; 16] = [
            2.0 / (right - left),
            0.0,
            0.0,
            0.0,
            0.0,
            2.0 / (top - bottom),
            0.0,
            0.0,
            0.0,
            0.0,
            -1.0,
            0.0,
            (right + left) / (left - right),
            (top + bottom) / (bottom - top),
            0.0,
            1.0,
        ];
        let bytes: Vec<u8> = projection
            .iter()
            .flat_map(|value| value.to_ne_bytes())
            .collect();
        queue.write_buffer(&self.projection, 0, &bytes);

        self.vertex_data.clear();
        self.index_data.clear();
        for list in crate::imgui_renderer::draw_lists(data) {
            self.vertex_data
                .extend_from_slice(as_bytes(list.vtx_buffer()));
            self.index_data
                .extend_from_slice(as_bytes(list.idx_buffer()));
        }
        // Buffer writes go by multiples of 4 bytes.
        self.vertex_data
            .resize(self.vertex_data.len().next_multiple_of(4).max(4), 0);
        self.index_data
            .resize(self.index_data.len().next_multiple_of(4).max(4), 0);
        upload(
            device,
            queue,
            &mut self.vertices,
            wgpu::BufferUsages::VERTEX,
            &self.vertex_data,
        );
        upload(
            device,
            queue,
            &mut self.indices,
            wgpu::BufferUsages::INDEX,
            &self.index_data,
        );
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )] // Pixel rectangles of a window.
    /// Draws `data` over the window, or into its columns `(left, width)` (lot SBS: the interface
    /// of one eye, squeezed when it is wider).
    #[allow(clippy::cast_precision_loss)] // Window sizes.
    fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        data: &DrawData,
        (width, height): (u32, u32),
        columns: Option<(u32, u32)>,
    ) {
        let (Some(group), Some(vertices), Some(indices)) =
            (&self.group, &self.vertices, &self.indices)
        else {
            return;
        };
        let [scale_x, scale_y] = data.framebuffer_scale;
        let drawn_width = (data.display_size[0] * scale_x).max(1.0);
        let (column_left, column_width) = columns.unwrap_or((0, width));
        let squeeze = column_width as f32 / drawn_width;
        let left_edge = column_left as f32;
        let right_edge = (column_left + column_width).min(width) as f32;
        pass.set_viewport(
            left_edge,
            0.0,
            right_edge - left_edge,
            height as f32,
            0.0,
            1.0,
        );
        let clip_offset = data.display_pos;
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        let mut bound = FONT_TEXTURE_ID;
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint16);
        let (mut vertex_base, mut index_base) = (0_i32, 0_u32);
        for list in crate::imgui_renderer::draw_lists(data) {
            for command in list.commands() {
                let DrawCmd::Elements {
                    count,
                    cmd_params:
                        DrawCmdParams {
                            clip_rect,
                            texture_id,
                            idx_offset,
                            vtx_offset,
                        },
                } = command
                else {
                    continue;
                };
                let id = texture_id.id();
                let Some(texture_group) = self.group_of(id) else {
                    continue;
                };
                if id != bound {
                    pass.set_bind_group(0, texture_group, &[]);
                    bound = id;
                }
                let left = ((clip_rect[0] - clip_offset[0]) * scale_x * squeeze + left_edge)
                    .max(left_edge);
                let top = ((clip_rect[1] - clip_offset[1]) * scale_y).max(0.0);
                let right = ((clip_rect[2] - clip_offset[0]) * scale_x * squeeze + left_edge)
                    .min(right_edge);
                let bottom = ((clip_rect[3] - clip_offset[1]) * scale_y).min(height as f32);
                if right <= left || bottom <= top {
                    continue;
                }
                pass.set_scissor_rect(
                    left as u32,
                    top as u32,
                    (right - left) as u32,
                    (bottom - top) as u32,
                );
                let first = index_base + idx_offset as u32;
                pass.draw_indexed(
                    first..first + count as u32,
                    vertex_base + i32::try_from(vtx_offset).unwrap_or(i32::MAX),
                    0..1,
                );
            }
            vertex_base += i32::try_from(list.vtx_buffer().len()).unwrap_or(i32::MAX);
            index_base += list.idx_buffer().len() as u32;
        }
        pass.set_scissor_rect(0, 0, width, height);
        pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
    }
}

/// Writes `data` into `slot`, made again when too small.
fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    slot: &mut Option<wgpu::Buffer>,
    usage: wgpu::BufferUsages,
    data: &[u8],
) {
    let needed = data.len() as u64;
    if slot.as_ref().is_none_or(|buffer| buffer.size() < needed) {
        *slot = Some(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("zax interface data"),
            size: needed.next_power_of_two(),
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    if let Some(buffer) = slot {
        queue.write_buffer(buffer, 0, data);
    }
}

/// The bytes of a draw list's vertex or index buffer.
fn as_bytes<T>(slice: &[T]) -> &[u8] {
    // SAFETY: the vertex and index types are plain data (`#[repr(C)]` floats and bytes, and
    // `u16`), and the byte view has the same lifetime as the slice.
    unsafe { std::slice::from_raw_parts(slice.as_ptr().cast(), std::mem::size_of_val(slice)) }
}
