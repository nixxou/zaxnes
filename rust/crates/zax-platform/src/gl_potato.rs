//! Lot POTATO-GL: the Mega Bezel's POTATO preset (`MBZ__5__POTATO__GDV`) on the GL renderer.
//!
//! librashader runs the slang presets on the wgpu window only; it has no GLES or WebGL runtime.
//! `tools/potato-bake` bakes the preset offline into GLSL ES 3.00 passes and a description of
//! them (`potato/chain.json`, librashader's reflection of every pass); this runner draws them, as
//! librashader's own runtimes do:
//!
//! * each pass renders into a framebuffer of the size its scale gives (the source's, the
//!   viewport's, the original's or an absolute one), the last into the window's rectangle;
//! * its input is sampled with its own filter and wrap, an earlier pass's output (`PassOutputN`,
//!   by alias) with the filter of the pass that drew it; mipmaps are made for a pass that asks for
//!   them on its input;
//! * the passes read by a later frame (`PassFeedbackN`) keep two framebuffers, swapped each
//!   frame; the last pass is then drawn into its own as well before the window;
//! * the uniforms are filled by their semantics (MVP, the sizes, `FrameCount`, the parameters) at
//!   the offsets the reflection gives, in the UBO or the push block (a second UBO here).
//!
//! The source and every framebuffer stay in GL's orientation (row 0 at the bottom): the baked
//! vertex shaders undo Vulkan's flip, so no pass turns the picture over.

use std::collections::HashMap;
use std::rc::Rc;

use glow::HasContext;
use serde::Deserialize;

/// The baked passes, in order: vertex and fragment GLSL ES 3.00.
const SOURCES: [(&str, &str); 14] = [
    (include_str!("../potato/pass0.vert"), include_str!("../potato/pass0.frag")),
    (include_str!("../potato/pass1.vert"), include_str!("../potato/pass1.frag")),
    (include_str!("../potato/pass2.vert"), include_str!("../potato/pass2.frag")),
    (include_str!("../potato/pass3.vert"), include_str!("../potato/pass3.frag")),
    (include_str!("../potato/pass4.vert"), include_str!("../potato/pass4.frag")),
    (include_str!("../potato/pass5.vert"), include_str!("../potato/pass5.frag")),
    (include_str!("../potato/pass6.vert"), include_str!("../potato/pass6.frag")),
    (include_str!("../potato/pass7.vert"), include_str!("../potato/pass7.frag")),
    (include_str!("../potato/pass8.vert"), include_str!("../potato/pass8.frag")),
    (include_str!("../potato/pass9.vert"), include_str!("../potato/pass9.frag")),
    (include_str!("../potato/pass10.vert"), include_str!("../potato/pass10.frag")),
    (include_str!("../potato/pass11.vert"), include_str!("../potato/pass11.frag")),
    (include_str!("../potato/pass12.vert"), include_str!("../potato/pass12.frag")),
    (include_str!("../potato/pass13.vert"), include_str!("../potato/pass13.frag")),
];

/// The description of the passes.
const CHAIN: &str = include_str!("../potato/chain.json");

/// The lookup textures the bake kept, by file name.
const LUT_FILES: [(&str, &[u8]); 4] = [
    ("trinitron-lut.png", include_bytes!("../potato/trinitron-lut.png")),
    ("inv-trinitron-lut.png", include_bytes!("../potato/inv-trinitron-lut.png")),
    ("nec-lut.png", include_bytes!("../potato/nec-lut.png")),
    ("ntsc-lut.png", include_bytes!("../potato/ntsc-lut.png")),
];

/// librashader's MVP (`librashader_runtime::quad::DEFAULT_MVP`): the quad's 0..1 onto the clip
/// space, column-major.
const DEFAULT_MVP: [f32; 16] = [
    2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 1.0,
];

// ------------------------------------------------------------------ chain.json

#[derive(Deserialize)]
struct ChainFile {
    passes: Vec<PassFile>,
    luts: Vec<LutFile>,
    parameters: Vec<ParameterValue>,
}

#[derive(Deserialize)]
struct ParameterValue {
    name: String,
    value: f32,
}

#[derive(Deserialize)]
struct LutFile {
    file: String,
    meta: LutMeta,
}

#[derive(Deserialize)]
struct LutMeta {
    wrap_mode: String,
    filter_mode: String,
}

#[derive(Deserialize)]
struct PassFile {
    meta: PassMeta,
    format: String,
    parameters: HashMap<String, ShaderParameter>,
    reflection: Reflection,
    vertex: StageFile,
    fragment: StageFile,
}

#[derive(Deserialize)]
struct ShaderParameter {
    initial: f32,
}

#[derive(Deserialize)]
struct PassMeta {
    alias: Option<String>,
    filter: String,
    wrap_mode: String,
    frame_count_mod: u32,
    srgb_framebuffer: bool,
    float_framebuffer: bool,
    mipmap_input: bool,
    scaling: Scale2D,
}

#[derive(Deserialize)]
struct Scale2D {
    x: Scaling,
    y: Scaling,
}

#[derive(Deserialize)]
struct Scaling {
    scale_type: String,
    factor: Factor,
}

#[derive(Deserialize, Clone, Copy)]
enum Factor {
    Float(f32),
    Absolute(i32),
}

#[derive(Deserialize)]
struct Reflection {
    ubo: Option<BufferMeta>,
    push_constant: Option<BufferMeta>,
    meta: ReflectionMeta,
}

#[derive(Deserialize)]
struct BufferMeta {
    size: u32,
}

#[derive(Deserialize)]
struct ReflectionMeta {
    param: HashMap<String, Variable>,
    unique: HashMap<String, Variable>,
    texture: HashMap<String, TextureBinding>,
    texture_size: HashMap<String, Variable>,
}

#[derive(Deserialize, Clone, Copy)]
struct Variable {
    offset: Offset,
}

#[derive(Deserialize, Clone, Copy)]
struct Offset {
    ubo: Option<usize>,
    push: Option<usize>,
}

#[derive(Deserialize)]
struct TextureBinding {
    binding: u32,
}

#[derive(Deserialize)]
struct StageFile {
    blocks: Vec<Bound>,
    samplers: Vec<Bound>,
}

#[derive(Deserialize)]
struct Bound {
    name: String,
    binding: u32,
}

// ------------------------------------------------------------------ semantics

/// What a texture binding of a pass reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Input {
    Original,
    Source,
    Output(usize),
    Feedback(usize),
    Lut(usize),
}

/// A size uniform of a pass: the size of one of its inputs.
#[derive(Debug, Clone, Copy)]
enum Unique {
    Mvp,
    OutputSize,
    FinalViewportSize,
    FrameCount,
    FrameDirection,
}

fn parse_input(name: &str, aliases: &[Option<String>]) -> Option<Input> {
    let number = |prefix: &str| name.strip_prefix(prefix).and_then(|n| n.parse::<usize>().ok());
    if name == "Original" {
        return Some(Input::Original);
    }
    if name == "Source" {
        return Some(Input::Source);
    }
    if let Some(n) = number("PassOutput") {
        return Some(Input::Output(n));
    }
    if let Some(n) = number("PassFeedback") {
        return Some(Input::Feedback(n));
    }
    if let Some(n) = number("User") {
        return Some(Input::Lut(n));
    }
    // A pass's alias, or its feedback (`<alias>Feedback`).
    aliases.iter().enumerate().find_map(|(index, alias)| {
        let alias = alias.as_deref()?;
        if name == alias {
            Some(Input::Output(index))
        } else if name.strip_suffix("Feedback") == Some(alias) {
            Some(Input::Feedback(index))
        } else {
            None
        }
    })
}

// ------------------------------------------------------------------ GL objects

/// A framebuffer of a pass and its colour texture.
struct Target {
    framebuffer: glow::Framebuffer,
    texture: glow::Texture,
    size: (i32, i32),
    mipmaps: bool,
}

struct Pass {
    program: glow::Program,
    /// The uniform bytes of the UBO and of the push block.
    ubo: Vec<u8>,
    push: Vec<u8>,
    ubo_buffer: Option<glow::Buffer>,
    push_buffer: Option<glow::Buffer>,
    /// Texture unit (the binding) and what it reads.
    textures: Vec<(u32, Input)>,
    sizes: Vec<(Variable, Input)>,
    uniques: Vec<(Variable, Unique)>,
    /// Each parameter's place, by name.
    parameters: Vec<(Variable, String)>,
    filter_linear: bool,
    wrap: u32,
    frame_count_mod: u32,
    internal_format: u32,
    srgb: bool,
    mipmap_input: bool,
    scale: [(ScaleKind, Factor); 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScaleKind {
    Input,
    Absolute,
    Viewport,
    Original,
}

/// The POTATO chain, ready to draw.
pub struct PotatoChain {
    gl: Rc<glow::Context>,
    passes: Vec<Pass>,
    outputs: Vec<Option<Target>>,
    feedback: Vec<Option<Target>>,
    /// The passes a later frame reads.
    fed_back: Vec<bool>,
    luts: Vec<(glow::Texture, bool, u32)>,
    vertex_array: glow::VertexArray,
    vertex_buffer: glow::Buffer,
    parameters: HashMap<String, f32>,
    embedded: bool,
}

impl PotatoChain {
    /// Compiles the baked passes for `gl`.
    ///
    /// # Errors
    ///
    /// A pass that does not compile or link, a framebuffer format the context lacks, or a broken
    /// bake.
    #[allow(clippy::too_many_lines)] // One pass after another, read from the bake.
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        let chain: ChainFile =
            serde_json::from_str(CHAIN).map_err(|error| format!("potato chain.json: {error}"))?;
        if chain.passes.len() != SOURCES.len() {
            return Err("potato: the bake and the sources disagree on the passes".to_owned());
        }
        let embedded = gl.version().is_embedded;
        let aliases: Vec<Option<String>> = chain.passes.iter().map(|pass| pass.meta.alias.clone()).collect();

        // The parameters: each shader's default, then the preset's values.
        let mut parameters = HashMap::new();
        for pass in &chain.passes {
            for (name, parameter) in &pass.parameters {
                parameters.entry(name.clone()).or_insert(parameter.initial);
            }
        }
        for value in &chain.parameters {
            parameters.insert(value.name.clone(), value.value);
        }

        let mut fed_back = vec![false; chain.passes.len()];
        let mut passes = Vec::with_capacity(chain.passes.len());
        for (index, (file, (vertex, fragment))) in chain.passes.iter().zip(SOURCES).enumerate() {
            let program = link(&gl, vertex, fragment, embedded).map_err(|error| format!("potato pass {index}: {error}"))?;
            let mut textures = Vec::new();
            for (name, binding) in &file.reflection.meta.texture {
                let input = parse_input(name, &aliases).ok_or_else(|| format!("potato pass {index}: texture {name}"))?;
                if let Input::Feedback(n) = input {
                    if let Some(flag) = fed_back.get_mut(n) {
                        *flag = true;
                    }
                }
                textures.push((binding.binding, input));
            }
            // SAFETY of the calls below: plain GL on the context the caller made current.
            unsafe {
                gl.use_program(Some(program));
                for (stage, suffix) in [(&file.vertex, "vertex"), (&file.fragment, "fragment")] {
                    for block in &stage.blocks {
                        let point = u32::from(block.name.starts_with("Push"));
                        if let Some(at) = gl.get_uniform_block_index(program, &block.name) {
                            gl.uniform_block_binding(program, at, point);
                        } else {
                            return Err(format!("potato pass {index}: {suffix} block {}", block.name));
                        }
                    }
                    for sampler in &stage.samplers {
                        if let Some(location) = gl.get_uniform_location(program, &sampler.name) {
                            #[allow(clippy::cast_possible_wrap)] // Bindings are below 32.
                            gl.uniform_1_i32(Some(&location), sampler.binding as i32);
                        }
                    }
                }
                gl.use_program(None);
            }
            let sizes = file
                .reflection
                .meta
                .texture_size
                .iter()
                .filter_map(|(name, variable)| parse_input(name, &aliases).map(|input| (*variable, input)))
                .collect();
            let uniques = file
                .reflection
                .meta
                .unique
                .iter()
                .filter_map(|(name, variable)| {
                    let unique = match name.as_str() {
                        "MVP" => Unique::Mvp,
                        "Output" => Unique::OutputSize,
                        "FinalViewport" => Unique::FinalViewportSize,
                        "FrameCount" => Unique::FrameCount,
                        "FrameDirection" => Unique::FrameDirection,
                        _ => return None,
                    };
                    Some((*variable, unique))
                })
                .collect();
            let ubo_size = file.reflection.ubo.as_ref().map_or(0, |ubo| ubo.size as usize);
            let push_size = file.reflection.push_constant.as_ref().map_or(0, |push| push.size as usize);
            let ubo_buffer = make_buffer(&gl, ubo_size)?;
            let push_buffer = make_buffer(&gl, push_size)?;
            let meta = &file.meta;
            let (internal_format, srgb) = if meta.srgb_framebuffer {
                (glow::SRGB8_ALPHA8, true)
            } else if meta.float_framebuffer || file.format.contains("16G16B16A16Sfloat") {
                (glow::RGBA16F, false)
            } else if file.format.contains("32G32B32A32Sfloat") {
                (glow::RGBA32F, false)
            } else {
                (glow::RGBA8, false)
            };
            passes.push(Pass {
                program,
                ubo: vec![0; ubo_size],
                push: vec![0; push_size],
                ubo_buffer,
                push_buffer,
                textures,
                sizes,
                uniques,
                parameters: file
                    .reflection
                    .meta
                    .param
                    .iter()
                    .map(|(name, variable)| (*variable, name.clone()))
                    .collect(),
                filter_linear: meta.filter == "Linear",
                wrap: wrap_of(&meta.wrap_mode, embedded),
                frame_count_mod: meta.frame_count_mod,
                internal_format,
                srgb,
                mipmap_input: meta.mipmap_input,
                scale: [scale_of(&meta.scaling.x), scale_of(&meta.scaling.y)],
            });
        }

        let mut luts = Vec::new();
        for lut in &chain.luts {
            let rgba = LUT_FILES
                .iter()
                .find(|(file, _)| *file == lut.file)
                .and_then(|(_, bytes)| decode_png(bytes));
            let texture = upload_lut(&gl, rgba.as_ref())?;
            luts.push((texture, lut.meta.filter_mode == "Linear", wrap_of(&lut.meta.wrap_mode, embedded)));
        }

        let (vertex_array, vertex_buffer) = make_quad(&gl)?;
        let count = passes.len();
        Ok(Self {
            gl,
            passes,
            outputs: (0..count).map(|_| None).collect(),
            feedback: (0..count).map(|_| None).collect(),
            fed_back,
            luts,
            vertex_array,
            vertex_buffer,
            parameters,
            embedded,
        })
    }

    /// Sets parameter `name` (a `#pragma parameter` of the shaders) to `value`.
    pub fn set_parameter(&mut self, name: &str, value: f32) {
        self.parameters.insert(name.to_owned(), value);
    }

    /// Draws `source` (`source_size` pixels, GL orientation) through the chain into the
    /// rectangle `viewport` (x, y from the bottom, width, height) of the framebuffer bound
    /// now, for frame `frame`.
    ///
    /// # Errors
    ///
    /// A framebuffer that cannot be made.
    #[allow(clippy::too_many_lines)]
    pub fn draw(
        &mut self,
        source: glow::Texture,
        source_size: (i32, i32),
        viewport: (i32, i32, i32, i32),
        frame: u64,
    ) -> Result<(), String> {
        let gl = Rc::clone(&self.gl);
        let window_framebuffer = unsafe { gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING) };
        let last = self.passes.len() - 1;
        let viewport_size = (viewport.2.max(1), viewport.3.max(1));

        // The feedback of the frame before is the output of then.
        for index in 0..self.passes.len() {
            if self.fed_back[index] {
                std::mem::swap(&mut self.outputs[index], &mut self.feedback[index]);
            }
        }

        // The sizes of the passes.
        let mut sizes = Vec::with_capacity(self.passes.len());
        let mut previous = source_size;
        for pass in &self.passes {
            let axis = |(kind, factor): (ScaleKind, Factor), source: i32, view: i32, original: i32| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
                let scaled = |base: i32, f: f32| ((base as f32 * f).round() as i32).max(1);
                match (kind, factor) {
                    (ScaleKind::Absolute, Factor::Absolute(n)) => n.max(1),
                    #[allow(clippy::cast_possible_truncation)]
                    (ScaleKind::Absolute, Factor::Float(f)) => (f.round() as i32).max(1),
                    (ScaleKind::Input, factor) => scaled(source, factor_f32(factor)),
                    (ScaleKind::Viewport, factor) => scaled(view, factor_f32(factor)),
                    (ScaleKind::Original, factor) => scaled(original, factor_f32(factor)),
                }
            };
            let size = (
                axis(pass.scale[0], previous.0, viewport_size.0, source_size.0),
                axis(pass.scale[1], previous.1, viewport_size.1, source_size.1),
            );
            sizes.push(size);
            previous = size;
        }

        // The framebuffers: one per pass but the last, and the last's own when it is read back.
        #[allow(clippy::needless_range_loop)] // The outputs, the feedback and the passes alike.
        for index in 0..self.passes.len() {
            let wants = index != last || self.fed_back[index];
            let mipmaps = self.passes.get(index + 1).is_some_and(|next| next.mipmap_input);
            if wants {
                ensure_target(&gl, &mut self.outputs[index], sizes[index], self.passes[index].internal_format, mipmaps, self.embedded)?;
                if self.fed_back[index] {
                    ensure_target(&gl, &mut self.feedback[index], sizes[index], self.passes[index].internal_format, mipmaps, self.embedded)?;
                }
            }
        }

        unsafe {
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vertex_array));
        }

        let mut source_texture = (source, source_size);
        for index in 0..self.passes.len() {
            let output_size = sizes[index];
            let to_window = index == last;
            // The last pass read back is drawn into its framebuffer, then into the window.
            let draws: &[bool] = if to_window && self.fed_back[index] { &[false, true] } else if to_window { &[true] } else { &[false] };
            for &window in draws {
                let (target_size, frame_rect) = if window {
                    (viewport_size, viewport)
                } else {
                    (output_size, (0, 0, output_size.0, output_size.1))
                };
                self.fill_uniforms(index, target_size, viewport_size, source_texture.1, source_size, &sizes, frame);
                let pass = &self.passes[index];
                unsafe {
                    if window {
                        gl.bind_framebuffer(glow::FRAMEBUFFER, window_framebuffer);
                    } else if let Some(target) = &self.outputs[index] {
                        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target.framebuffer));
                    }
                    gl.viewport(frame_rect.0, frame_rect.1, frame_rect.2, frame_rect.3);
                    let srgb_out = pass.srgb && !window;
                    if !self.embedded {
                        if srgb_out {
                            gl.enable(glow::FRAMEBUFFER_SRGB);
                        } else {
                            gl.disable(glow::FRAMEBUFFER_SRGB);
                        }
                    }
                    gl.use_program(Some(pass.program));
                    if let Some(buffer) = pass.ubo_buffer {
                        gl.bind_buffer(glow::UNIFORM_BUFFER, Some(buffer));
                        gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, &pass.ubo);
                        gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(buffer));
                    }
                    if let Some(buffer) = pass.push_buffer {
                        gl.bind_buffer(glow::UNIFORM_BUFFER, Some(buffer));
                        gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, &pass.push);
                        gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(buffer));
                    }
                    for &(unit, input) in &pass.textures {
                        let (texture, linear, wrap) = match input {
                            Input::Original => (Some(source), self.passes[0].filter_linear, self.passes[0].wrap),
                            Input::Source => (Some(source_texture.0), pass.filter_linear, pass.wrap),
                            Input::Output(n) => (
                                self.outputs.get(n).and_then(Option::as_ref).map(|t| t.texture),
                                self.passes.get(n).is_some_and(|p| p.filter_linear),
                                self.passes.get(n).map_or(glow::CLAMP_TO_EDGE, |p| p.wrap),
                            ),
                            Input::Feedback(n) => (
                                self.feedback.get(n).and_then(Option::as_ref).map(|t| t.texture),
                                self.passes.get(n).is_some_and(|p| p.filter_linear),
                                self.passes.get(n).map_or(glow::CLAMP_TO_EDGE, |p| p.wrap),
                            ),
                            Input::Lut(n) => self.luts.get(n).map_or((None, false, glow::CLAMP_TO_EDGE), |(t, l, w)| (Some(*t), *l, *w)),
                        };
                        // GLES 3.0 and WebGL2 filter a 32-bit float texture linearly only with
                        // OES_texture_float_linear: without it the texture reads black. The one
                        // pass that writes such a texture (the cache of the screen's placement)
                        // is read at texel centres, so the nearest texel gives the same values.
                        let float32 = match input {
                            Input::Output(n) | Input::Feedback(n) => {
                                self.passes.get(n).is_some_and(|p| p.internal_format == glow::RGBA32F)
                            }
                            Input::Source => index
                                .checked_sub(1)
                                .and_then(|before| self.passes.get(before))
                                .is_some_and(|p| p.internal_format == glow::RGBA32F),
                            _ => false,
                        };
                        let linear = linear && !(self.embedded && float32);
                        gl.active_texture(glow::TEXTURE0 + unit);
                        gl.bind_texture(glow::TEXTURE_2D, texture);
                        if texture.is_some() {
                            let mipmapped = input == Input::Source && pass.mipmap_input;
                            set_sampling(&gl, linear, wrap, mipmapped);
                        }
                    }
                    gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
                }
            }
            if index != last {
                if let Some(target) = &self.outputs[index] {
                    if target.mipmaps {
                        unsafe {
                            gl.bind_texture(glow::TEXTURE_2D, Some(target.texture));
                            gl.generate_mipmap(glow::TEXTURE_2D);
                        }
                    }
                    source_texture = (target.texture, target.size);
                }
            }
        }

        unsafe {
            if !self.embedded {
                gl.disable(glow::FRAMEBUFFER_SRGB);
            }
            for unit in 0..16 {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, window_framebuffer);
        }
        Ok(())
    }

    /// Writes the uniforms of pass `index` into its byte buffers.
    #[allow(clippy::too_many_arguments)]
    fn fill_uniforms(
        &mut self,
        index: usize,
        output: (i32, i32),
        viewport: (i32, i32),
        source: (i32, i32),
        original: (i32, i32),
        sizes: &[(i32, i32)],
        frame: u64,
    ) {
        let size_of = |input: Input| match input {
            Input::Original => original,
            Input::Source => source,
            Input::Output(n) | Input::Feedback(n) => sizes.get(n).copied().unwrap_or((1, 1)),
            Input::Lut(_) => (1, 1),
        };
        let parameters = &self.parameters;
        let pass = &mut self.passes[index];
        let sizes_list: Vec<(Variable, (i32, i32))> = pass.sizes.iter().map(|(v, input)| (*v, size_of(*input))).collect();
        for (variable, size) in sizes_list {
            write_size(pass, variable, size);
        }
        let uniques = pass.uniques.clone();
        for (variable, unique) in uniques {
            match unique {
                Unique::Mvp => {
                    let mut bytes = [0u8; 64];
                    for (chunk, value) in bytes.chunks_exact_mut(4).zip(DEFAULT_MVP) {
                        chunk.copy_from_slice(&value.to_le_bytes());
                    }
                    write_bytes(pass, variable, &bytes);
                }
                Unique::OutputSize => write_size(pass, variable, output),
                Unique::FinalViewportSize => write_size(pass, variable, viewport),
                Unique::FrameCount => {
                    #[allow(clippy::cast_possible_truncation)] // A frame count wraps.
                    let count = if pass.frame_count_mod > 0 {
                        (frame % u64::from(pass.frame_count_mod)) as u32
                    } else {
                        frame as u32
                    };
                    write_bytes(pass, variable, &count.to_le_bytes());
                }
                Unique::FrameDirection => write_bytes(pass, variable, &1i32.to_le_bytes()),
            }
        }
        let places: Vec<(Variable, f32)> = pass
            .parameters
            .iter()
            .map(|(variable, name)| (*variable, parameters.get(name).copied().unwrap_or(0.0)))
            .collect();
        for (variable, value) in places {
            write_bytes(pass, variable, &value.to_le_bytes());
        }
    }
}

impl Drop for PotatoChain {
    fn drop(&mut self) {
        let gl = &self.gl;
        unsafe {
            for pass in &self.passes {
                gl.delete_program(pass.program);
                for buffer in [pass.ubo_buffer, pass.push_buffer].into_iter().flatten() {
                    gl.delete_buffer(buffer);
                }
            }
            for target in self.outputs.iter().chain(&self.feedback).flatten() {
                gl.delete_framebuffer(target.framebuffer);
                gl.delete_texture(target.texture);
            }
            for (texture, _, _) in &self.luts {
                gl.delete_texture(*texture);
            }
            gl.delete_vertex_array(self.vertex_array);
            gl.delete_buffer(self.vertex_buffer);
        }
    }
}

// ------------------------------------------------------------------ helpers

fn factor_f32(factor: Factor) -> f32 {
    match factor {
        Factor::Float(f) => f,
        #[allow(clippy::cast_precision_loss)]
        Factor::Absolute(n) => n as f32,
    }
}

fn scale_of(scaling: &Scaling) -> (ScaleKind, Factor) {
    let kind = match scaling.scale_type.as_str() {
        "Absolute" => ScaleKind::Absolute,
        "Viewport" => ScaleKind::Viewport,
        "Original" => ScaleKind::Original,
        _ => ScaleKind::Input,
    };
    (kind, scaling.factor)
}

fn wrap_of(mode: &str, embedded: bool) -> u32 {
    match mode {
        "Repeat" => glow::REPEAT,
        "MirroredRepeat" => glow::MIRRORED_REPEAT,
        // WebGL2 and GLES 3.0 have no border clamp: the edge stands in for the border's black.
        "ClampToBorder" if !embedded => glow::CLAMP_TO_BORDER,
        _ => glow::CLAMP_TO_EDGE,
    }
}

fn write_bytes(pass: &mut Pass, variable: Variable, bytes: &[u8]) {
    for (buffer, offset) in [(&mut pass.ubo, variable.offset.ubo), (&mut pass.push, variable.offset.push)] {
        if let Some(offset) = offset {
            if let Some(slot) = buffer.get_mut(offset..offset + bytes.len()) {
                slot.copy_from_slice(bytes);
            }
        }
    }
}

#[allow(clippy::cast_precision_loss)] // Sizes below 2^24.
fn write_size(pass: &mut Pass, variable: Variable, (width, height): (i32, i32)) {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let mut bytes = [0u8; 16];
    for (chunk, value) in bytes.chunks_exact_mut(4).zip([w, h, 1.0 / w, 1.0 / h]) {
        chunk.copy_from_slice(&value.to_le_bytes());
    }
    write_bytes(pass, variable, &bytes);
}

fn compile(gl: &glow::Context, kind: u32, source: &str) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            Ok(shader)
        } else {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            Err(log)
        }
    }
}

fn link(gl: &glow::Context, vertex: &str, fragment: &str, embedded: bool) -> Result<glow::Program, String> {
    // A desktop context takes the GLSL ES source under `#version 330 core`.
    let adapt = |source: &str| {
        if embedded {
            source.to_owned()
        } else {
            source.replacen("#version 300 es", "#version 330 core", 1)
        }
    };
    let vertex = compile(gl, glow::VERTEX_SHADER, &adapt(vertex))?;
    let fragment = compile(gl, glow::FRAGMENT_SHADER, &adapt(fragment)).inspect_err(|_| unsafe {
        gl.delete_shader(vertex);
    })?;
    unsafe {
        let program = gl.create_program()?;
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);
        if gl.get_program_link_status(program) {
            Ok(program)
        } else {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            Err(log)
        }
    }
}

fn make_buffer(gl: &glow::Context, size: usize) -> Result<Option<glow::Buffer>, String> {
    if size == 0 {
        return Ok(None);
    }
    unsafe {
        let buffer = gl.create_buffer()?;
        gl.bind_buffer(glow::UNIFORM_BUFFER, Some(buffer));
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // A few KiB.
        gl.buffer_data_size(glow::UNIFORM_BUFFER, size as i32, glow::DYNAMIC_DRAW);
        gl.bind_buffer(glow::UNIFORM_BUFFER, None);
        Ok(Some(buffer))
    }
}

fn make_quad(gl: &glow::Context) -> Result<(glow::VertexArray, glow::Buffer), String> {
    // x, y, z, w, u, v: the 0..1 quad with its texture coordinates, a strip.
    let vertices: [f32; 24] = [
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, //
        1.0, 0.0, 0.0, 1.0, 1.0, 0.0, //
        0.0, 1.0, 0.0, 1.0, 0.0, 1.0, //
        1.0, 1.0, 0.0, 1.0, 1.0, 1.0,
    ];
    let mut bytes = Vec::with_capacity(vertices.len() * 4);
    for value in vertices {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    unsafe {
        let vertex_array = gl.create_vertex_array()?;
        let buffer = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vertex_array));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 4, glow::FLOAT, false, 24, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, 24, 16);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        Ok((vertex_array, buffer))
    }
}

fn set_sampling(gl: &glow::Context, linear: bool, wrap: u32, mipmapped: bool) {
    let mag = if linear { glow::LINEAR } else { glow::NEAREST };
    let min = match (linear, mipmapped) {
        (true, true) => glow::LINEAR_MIPMAP_LINEAR,
        (false, true) => glow::NEAREST_MIPMAP_NEAREST,
        (true, false) => glow::LINEAR,
        (false, false) => glow::NEAREST,
    };
    #[allow(clippy::cast_possible_wrap)] // GL enums.
    unsafe {
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, mag as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, min as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap as i32);
    }
}

fn ensure_target(
    gl: &glow::Context,
    slot: &mut Option<Target>,
    size: (i32, i32),
    internal_format: u32,
    mipmaps: bool,
    embedded: bool,
) -> Result<(), String> {
    if slot.as_ref().is_some_and(|target| target.size == size && target.mipmaps == mipmaps) {
        return Ok(());
    }
    if let Some(old) = slot.take() {
        unsafe {
            gl.delete_framebuffer(old.framebuffer);
            gl.delete_texture(old.texture);
        }
    }
    let (format, kind) = match internal_format {
        glow::RGBA16F => (glow::RGBA, if embedded { glow::HALF_FLOAT } else { glow::FLOAT }),
        glow::RGBA32F => (glow::RGBA, glow::FLOAT),
        _ => (glow::RGBA, glow::UNSIGNED_BYTE),
    };
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        #[allow(clippy::cast_possible_wrap)] // GL enums.
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            internal_format as i32,
            size.0,
            size.1,
            0,
            format,
            kind,
            glow::PixelUnpackData::Slice(None),
        );
        set_sampling(gl, true, glow::CLAMP_TO_EDGE, false);
        if mipmaps {
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        let framebuffer = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(texture), 0);
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        if status != glow::FRAMEBUFFER_COMPLETE {
            gl.delete_framebuffer(framebuffer);
            gl.delete_texture(texture);
            return Err(format!("potato: framebuffer 0x{internal_format:X} incomplete (0x{status:X})"));
        }
        *slot = Some(Target { framebuffer, texture, size, mipmaps });
    }
    Ok(())
}

/// A PNG as RGBA8 rows, top row first, with its size.
fn decode_png(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).ok()?;
    let pixels = &buffer[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels.to_vec(),
        png::ColorType::Rgb => pixels.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => pixels.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => pixels.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((rgba, info.width, info.height))
}

/// A lookup texture, or a 1x1 transparent one for an image the bake left out.
fn upload_lut(gl: &glow::Context, image: Option<&(Vec<u8>, u32, u32)>) -> Result<glow::Texture, String> {
    let blank = (vec![0u8; 4], 1, 1);
    let (pixels, width, height) = image.unwrap_or(&blank);
    unsafe {
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        #[allow(clippy::cast_possible_wrap)] // Small images.
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            *width as i32,
            *height as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(pixels)),
        );
        set_sampling(gl, true, glow::CLAMP_TO_EDGE, false);
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(texture)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn the_bake_reads_and_names_every_input() {
        let chain: ChainFile = serde_json::from_str(CHAIN).expect("chain.json");
        assert_eq!(chain.passes.len(), SOURCES.len());
        let aliases: Vec<Option<String>> = chain.passes.iter().map(|pass| pass.meta.alias.clone()).collect();
        for (index, pass) in chain.passes.iter().enumerate() {
            for name in pass.reflection.meta.texture.keys() {
                assert!(parse_input(name, &aliases).is_some(), "pass {index}: {name}");
            }
        }
        for lut in &chain.luts {
            if !lut.file.is_empty() {
                let bytes = LUT_FILES.iter().find(|(file, _)| *file == lut.file).expect("lut").1;
                assert!(decode_png(bytes).is_some(), "{}", lut.file);
            }
        }
    }
}
