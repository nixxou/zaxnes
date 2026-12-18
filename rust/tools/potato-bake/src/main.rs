//! Lot POTATO-GL: bakes a slang preset into GLSL ES 3.00 passes for Zaxnes' GL renderer.
//!
//! `potato-bake <preset.slangp> <out folder>`. Each pass goes through librashader as the wgpu
//! runtime takes it (glslang to SPIR-V, the naga lowering of the WGSL target), then naga writes it
//! as GLSL ES 3.00 instead of WGSL. Written to the out folder:
//!
//! * `pass<N>.vert`, `pass<N>.frag`: the GLSL ES sources (a desktop GL 3.3 context takes them
//!   with their `#version` line replaced);
//! * `chain.json`: the passes' preset settings (scale, filter, wrap, formats, mipmaps, alias), the
//!   reflection of each (librashader's semantics of every uniform member and texture), the names
//!   naga gave each uniform block and each combined sampler with the binding it stands for (ES 3.00
//!   has no `layout(binding)`), the parameters and the lookup textures;
//! * the lookup textures' image files, copied as they are.
//!
//! A desktop tool, run by hand: never part of the shipped binary.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use librashader_reflect::back::targets::WGSL;
use librashader_reflect::back::CompileShader;
use librashader_reflect::front::SpirvCompilation;
use librashader_reflect::reflect::naga::{Naga, NagaLoweringOptions};
use librashader_reflect::reflect::presets::CompilePresetTarget;
use librashader_reflect::reflect::ReflectShader;
use serde::Serialize;

/// The lookup textures of the Mega Bezel's frame and background, left out of the bake.
const FRAME_TEXTURES: [&str; 3] = ["ScreenPlacementImage", "BackgroundImage", "BackgroundVertImage"];

#[derive(Debug)]
struct BakeError(String);

macro_rules! from_error {
    ($($t:ty),*) => {$(
        impl From<$t> for BakeError {
            fn from(error: $t) -> Self {
                Self(format!("{error:?}"))
            }
        }
    )*};
}

from_error!(
    librashader_preprocess::PreprocessError,
    librashader_reflect::error::ShaderReflectError,
    librashader_reflect::error::ShaderCompileError,
    librashader_presets::ParsePresetError,
    image::ImageError,
    std::io::Error,
    serde_json::Error,
    naga::back::glsl::Error,
    naga::WithSpan<naga::valid::ValidationError>
);

/// A uniform block or a combined sampler of a GLSL stage, by the name naga gave it.
#[derive(Serialize)]
struct Bound {
    name: String,
    group: u32,
    binding: u32,
    /// For a combined sampler: the binding of its sampler.
    sampler: Option<(u32, u32)>,
}

#[derive(Serialize)]
struct Stage {
    file: String,
    blocks: Vec<Bound>,
    samplers: Vec<Bound>,
}

#[derive(Serialize)]
struct Pass {
    index: usize,
    name: String,
    meta: librashader_presets::PassMeta,
    /// The format the shader asks for (`#pragma format`), before the preset's overrides.
    format: String,
    parameters: BTreeMap<String, librashader_preprocess::ShaderParameter>,
    reflection: librashader_reflect::reflect::ShaderReflection,
    vertex: Stage,
    fragment: Stage,
}

#[derive(Serialize)]
struct Lut {
    name: String,
    file: String,
    meta: librashader_presets::TextureMeta,
}

#[derive(Serialize)]
struct Chain {
    preset: String,
    passes: Vec<Pass>,
    luts: Vec<Lut>,
    /// The values the preset file sets for parameters, over the shaders' own.
    parameters: Vec<librashader_presets::ParameterMeta>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(preset), Some(out)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: potato-bake <preset.slangp> <out folder>");
        std::process::exit(2);
    };
    if let Err(error) = bake(Path::new(preset), Path::new(out)) {
        eprintln!("bake failed: {}", error.0);
        std::process::exit(1);
    }
}

fn bake(preset_path: &Path, out: &Path) -> Result<(), BakeError> {
    std::fs::create_dir_all(out)?;
    let preset = librashader_presets::ShaderPreset::try_parse(
        preset_path,
        librashader_presets::ShaderFeatures::NONE,
    )?;
    let luts: Vec<(PathBuf, librashader_presets::TextureMeta)> = preset
        .textures
        .iter()
        .map(|texture| (texture.path.clone(), texture.meta.clone()))
        .collect();
    let preset_parameters = preset.parameters.clone();
    let pack = librashader_pack::ShaderPresetPack::load_from_preset::<BakeError>(preset)?;

    let (passes, semantics) = WGSL::compile_preset_passes::<SpirvCompilation, Naga, BakeError>(
        pack.passes,
        pack.textures.iter().map(|texture| &texture.meta),
    )?;

    let mut baked = Vec::new();
    for (index, (resource, mut reflect)) in passes.into_iter().enumerate() {
        let reflection = reflect.reflect(index, &semantics)?;
        let compiled = reflect.compile(NagaLoweringOptions {
            write_pcb_as_ubo: true,
            sampler_bind_group: 1,
            suppress_derivative_uniformity: true,
        })?;
        let vertex = write_stage(
            &compiled.context.vertex,
            naga::ShaderStage::Vertex,
            &out.join(format!("pass{index}.vert")),
        )?;
        let fragment = write_stage(
            &compiled.context.fragment,
            naga::ShaderStage::Fragment,
            &out.join(format!("pass{index}.frag")),
        )?;
        baked.push(Pass {
            index,
            name: resource
                .data
                .name
                .as_ref()
                .map_or_else(String::new, ToString::to_string),
            meta: resource.meta,
            format: format!("{:?}", resource.data.format),
            parameters: resource
                .data
                .parameters
                .iter()
                .map(|(id, parameter)| (id.to_string(), parameter.clone()))
                .collect(),
            reflection,
            vertex,
            fragment,
        });
        eprintln!("pass {index}: {}", baked[index].name);
    }

    let mut lut_list = Vec::new();
    for (path, meta) in luts {
        // The television frame's images are not baked (no frame here): the runner gives the
        // textures named here a 1x1 transparent picture instead (`file` empty).
        let frame_only = FRAME_TEXTURES.contains(&meta.name.as_str());
        let file = if frame_only {
            String::new()
        } else {
            path.file_name()
                .map_or_else(|| "lut.png".to_owned(), |name| name.to_string_lossy().into_owned())
        };
        if !frame_only {
            std::fs::copy(&path, out.join(&file))?;
        }
        lut_list.push(Lut { name: meta.name.to_string(), file, meta });
    }

    let chain = Chain {
        preset: preset_path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        passes: baked,
        luts: lut_list,
        parameters: preset_parameters,
    };
    std::fs::write(out.join("chain.json"), serde_json::to_string_pretty(&chain)?)?;
    Ok(())
}

/// Writes one stage of a pass as GLSL ES 3.00 and gives its uniform blocks and samplers.
fn write_stage(module: &naga::Module, stage: naga::ShaderStage, path: &Path) -> Result<Stage, BakeError> {
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    let info = validator.validate(module)?;
    let entry_point = module
        .entry_points
        .iter()
        .find(|entry| entry.stage == stage)
        .map(|entry| entry.name.clone())
        .ok_or_else(|| BakeError(format!("no {stage:?} entry point")))?;
    let options = naga::back::glsl::Options {
        version: naga::back::glsl::Version::Embedded { version: 300, is_webgl: true },
        ..Default::default()
    };
    let pipeline = naga::back::glsl::PipelineOptions {
        shader_stage: stage,
        entry_point,
        multiview: None,
    };
    let mut source = String::new();
    let mut writer = naga::back::glsl::Writer::new(
        &mut source,
        module,
        &info,
        &options,
        &pipeline,
        naga::proc::BoundsCheckPolicies::default(),
    )?;
    let reflection = writer.write()?;

    let binding_of = |handle: naga::Handle<naga::GlobalVariable>| {
        module.global_variables[handle]
            .binding
            .as_ref()
            .map_or((u32::MAX, u32::MAX), |binding| (binding.group, binding.binding))
    };
    let mut blocks: Vec<Bound> = reflection
        .uniforms
        .iter()
        .map(|(handle, name)| {
            let (group, binding) = binding_of(*handle);
            Bound { name: name.clone(), group, binding, sampler: None }
        })
        .collect();
    blocks.sort_by(|a, b| a.name.cmp(&b.name));
    let mut samplers: Vec<Bound> = reflection
        .texture_mapping
        .iter()
        .map(|(name, mapping)| {
            let (group, binding) = binding_of(mapping.texture);
            Bound {
                name: name.clone(),
                group,
                binding,
                sampler: mapping.sampler.map(binding_of),
            }
        })
        .collect();
    samplers.sort_by(|a, b| a.name.cmp(&b.name));

    // ES 3.00 wants `#version` on the first line: the note goes last.
    let _ = writeln!(source, "// Baked by tools/potato-bake (lot POTATO-GL): do not edit.");
    std::fs::write(path, source)?;
    Ok(Stage {
        file: path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        blocks,
        samplers,
    })
}
