# POTATO-GL: the Mega Bezel POTATO look in the internal GL renderer

Owner request, 2026-12-19: "je veut le potato, j'ai pas besoin du cadre tv, la courbure doit etre
tres legere". The slang presets run through librashader on the wgpu window only; librashader has
no GLES/WebGL runtime, so the web build, Android and the GL backend have no CRT look. This lot
brings `MBZ__5__POTATO__GDV` (Mega Bezel, GPL-3, HyperspaceMadness; Guest's CRT, Dogway's grade)
to the GL renderer, without its television frame and with a very light curvature.

## The preset

`bezel/Mega_Bezel/Presets/Base_CRT_Presets/Root_Presets/MBZ__5__POTATO__GDV.slangp`, 14 passes:

| # | Shader | Alias | Notes |
|---|---|---|---|
| 0 | guest/extras/hsm-drez-none | DerezedPass | source scale |
| 1 | base/cache-info-potato-params | InfoCachePass | the screen placement, cached |
| 2 | guest/extras/hsm-fetch-drez-output | | |
| 3 | dogway/hsm-grade | ColorCorrectPass | 1047 lines |
| 4 | base/stock | PrePass | linear |
| 5 | guest/hsm-avg-lum | AvgLumPass | |
| 6 | guest/hsm-interlace-and-linearize | LinearizePass | |
| 7-8 | guest/hsm-gaussian H/V | GlowPass | |
| 9-10 | guest/hsm-bloom H/V | BloomPass | |
| 11 | guest/hsm-crt-guest-advanced-potato | | viewport |
| 12 | guest/hsm-deconvergence-potato | CRTPass | viewport |
| 13 | base/post-crt-prep-potato | PostCRTPass | viewport: curvature, corners, placement |

## Plan

1. **Bake, offline** (a desktop tool, never in the shipped binary): librashader-preprocess and
   librashader-reflect read the preset and compile each pass to SPIR-V with its reflection (the
   semantics of every uniform and texture); naga writes it as GLSL ES 3.00 (WebGL2, GLES3; desktop
   GL takes the same source under `#version 330`). The result is committed: one vertex and one
   fragment source per pass, and a description of the passes (scale, filter, wrap, format,
   mipmaps, aliases, feedback) and of each uniform's semantic and place.
2. **Run** (zax-platform, GL, every platform): a small chain runner draws the baked passes with
   their framebuffers, fills the semantics (MVP, sizes, FrameCount, parameters) and the textures
   (Source, Original, PassOutput, PassFeedback, aliases), and draws the last into the picture's
   rectangle of the window.
3. **Wire**: a setting for the GL look, the scene drawn at the console's lines as the slang path
   does (`shader_lines`), the parameters of the frame and curvature set for "no frame, very light
   curvature".
4. **Check** against the slang preset through librashader on wgpu (same frame, compared).

## What the preset needs from the runner

- Textures: `SamplerLUT1`-`SamplerLUT4` (Dogway's grade LUTs), `ScreenPlacementImage`,
  `BackgroundImage`, `BackgroundVertImage` (the last ones are the frame's: a 1x1 black stands in).
- Framebuffers: sRGB (passes 0, 2), float (6-13: RGBA16F; WebGL2 needs
  `EXT_color_buffer_float`, GLES3 `EXT_color_buffer_half_float`), mipmapped inputs (4, 5, 13),
  absolute scales (7-9: 800 x 600), viewport scales (11-13).
- No history and no feedback seen in the preset file; the shaders' reflection will say for sure
  (`PassFeedback`, `OriginalHistory`).

## How the bake is done

librashader-reflect's WGSL target (the one the wgpu runtime uses) gives, per pass, the lowered
naga modules (`NagaWgslContext`) and the reflection; naga 30 writes them as GLSL (`glsl-out`,
already in the cache) instead of WGSL. Options as the wgpu runtime: `write_pcb_as_ubo: true`, the
samplers in their own group. In ES 3.00 there is no `layout(binding)`: the bake records the name
naga gives each uniform block and each combined sampler, with the binding it stands for.

## Progress

- 2026-12-19: worktree G:\3DSen\wt-potato (feat/potato-gl from dev de52505b). Plan written.
- 2026-12-19: step 1 done. `tools/potato-bake` (own workspace, `cargo build --offline --release`,
  target dir G:\3DSen\tgt-potato-bake) bakes all 14 passes: `crates/zax-platform/potato/`
  (pass<N>.vert/.frag GLSL ES 3.00, chain.json 1 MB, the four LUTs; the frame's images left out).
  Command: `potato-bake <slang-shaders>/bezel/Mega_Bezel/Presets/Base_CRT_Presets/Root_Presets/MBZ__5__POTATO__GDV.slangp crates/zax-platform/potato`.
  Every pass's UBO is the whole Mega Bezel parameter set (hundreds of floats).
- Next: step 2, the runner in zax-platform (`gl_potato.rs`): programs, framebuffers, semantics.
