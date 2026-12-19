// The scene pass of the wgpu backend, the WGSL twin of scene.vert and scene.frag: albedo of
// REQ-SCN-034, visible-rectangle clipping of REQ-SCN-036, hard shadow of REQ-SCN-030/031 and
// the Lambert shading of REQ-SCN-028, written linear (AMD-021 R2-009). The transfer functions
// and the deformation come from common.wgsl, prepended by the renderer.

struct Frame {
    view_projection: mat4x4<f32>,
    light_view_projection: mat4x4<f32>,
    clip_rect: vec4<f32>,
    // xyz the linear light colour, w the ambient term.
    light_ambient: vec4<f32>,
    // x time, y shadow strength, z shadow bias, w normal offset.
    params: vec4<f32>,
    // The light direction of the scene buckets, then the HUD's.
    light: array<vec4<f32>, 2>,
    // AMD-049 REQ-SCN-075: the eye in the scene frame, which the backdrop's reflection model needs
    // for its view vector `V`. Written whatever the variant, read only by ZAX_BACKDROP — the
    // OpenGL path gives it to the backdrop program alone, which has no equivalent here: a frame
    // block has one layout. Sixteen bytes of a `write_buffer` a frame already makes, no branch.
    eye: vec4<f32>,
    // AMD-043 REQ-SCN-067: the per-axis curvature constants, xyz each, the arc pivot in bend_k.w
    // and "this axis bends" as 1 or 0 in bend_on. Written by `frame_bytes` whatever the variant,
    // because the frame block has one layout; read only by the ZAX_BEND variant below.
    bend_k: vec4<f32>,
    bend_f: vec4<f32>,
    bend_h: vec4<f32>,
    bend_on: vec4<f32>,
    // AMD-055: x the voxel cell side of REQ-SCN-081 (`SceneConstants::voxel_cell`), yzw the
    // vertical the floor definition of REQ-SCN-084 is written against (`style::floor_vertical`).
    // Both written whatever the variant, read only by ZAX_VOXEL_GRID and ZAX_FLOOR_MASK: the floor
    // vertical rides in the three spare slots of a `vec4` the block already had, so the frame
    // block does **not** grow for the reflections and a Classic frame copies no more bytes than it
    // copied after step 2.
    style: vec4<f32>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var palette: texture_2d<f32>;
@group(0) @binding(2) var shadow_map: texture_depth_2d;

//#ifdef ZAX_BEND
// What bend.wgsl reads its constants through: the chunk is shared with the shadow module, whose
// frame block is a different struct under a different name.
fn frame_bend_k() -> vec4<f32> { return frame.bend_k; }
fn frame_bend_f() -> vec4<f32> { return frame.bend_f; }
fn frame_bend_h() -> vec4<f32> { return frame.bend_h; }
fn frame_bend_on() -> vec4<f32> { return frame.bend_on; }
//#endif

// The textures of group 2 and zax_index_texel / zax_color_texel come from textures_bound.wgsl
// or textures_bindless.wgsl, appended by the renderer.

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) scene: vec3<f32>,
    @location(1) normal: vec3<f32>,
//#ifdef ZAX_CENTROID
    // AMD-058 REQ-SCN-065: interpolated at the centroid of the samples the fragment covers,
    // which is always inside them. A fragment on the edge of a wall whose pixel centre falls
    // *outside* the triangle otherwise gets an extrapolated `uv`, the `floor` below then lands
    // one texel past the face, and the atlas returns a neighbour's texel — a light line one pixel
    // wide along the joint. Only ever asked for when the buffer is multisampled; with
    // `video.anti_alias` = 0 the centroid **is** the pixel centre, so the variant would change
    // nothing and is not built (the handheld default).
    @location(2) @interpolate(perspective, centroid) uv: vec2<f32>,
//#else
    @location(2) uv: vec2<f32>,
//#endif
    @location(3) @interpolate(flat) run: u32,
//#ifdef ZAX_BEND
    // The position the curvature of REQ-SCN-067 placed this vertex at, which the shadow lookup
    // reads (the shadow map holds the bent geometry, REQ-SCN-068). Without the variant the
    // fragment stage reads `scene`, exactly as before the amendment, and this varying does not
    // exist — which is the whole point of its being a variant (`preprocess.rs`).
    @location(4) bent: vec3<f32>,
//#endif
//#if ZAX_VOXEL_GRID || ZAX_PIXEL_SHADOW
    // AMD-055 REQ-SCN-081 and REQ-SCN-082: the position and the normal in the **mesh's local
    // frame** (REQ-E3D-504 for GREEDY and GREEDY_MULTICOLOR, REQ-E3D-522 for MARCHING), before
    // the animated deformation, before the object's transform and before the curvature. That is
    // the frame both requirements evaluate in, and it is why the grooves and the shadow squares
    // follow the object's scale, its rotation and the curved surface.
    @location(5) local: vec3<f32>,
    @location(6) local_normal: vec3<f32>,
//#endif
//#ifdef ZAX_PIXEL_SHADOW
    // AMD-055 REQ-SCN-082: the placement the fragment stage needs to transform a voxel centre
    // like a vertex. The snapping varies **across** a face, so it cannot be done in the vertex
    // stage; and the placements are a storage buffer the fragment stage cannot see, so the linear
    // part of this instance's travels. Only the **linear part**, nine floats rather than sixteen:
    // the placement is affine, so the translation cancels in the difference between the snapped
    // point and the fragment's own. `flat` because a placement is one value per instance.
    @location(7) @interpolate(flat) model_row0: vec3<f32>,
    @location(8) @interpolate(flat) model_row1: vec3<f32>,
    @location(9) @interpolate(flat) model_row2: vec3<f32>,
    @location(10) @interpolate(flat) deform_tile: vec3<f32>,
//#endif
//#ifdef ZAX_FLOOR_MASK
    // AMD-055 REQ-SCN-084: the normal in the scene frame **before the curvature**, which is the
    // frame the floor definition is written in ("la normale, exprimée dans le repère de scène
    // avant courbure"). The curvature overwrites `normal` below (REQ-SCN-068 transports it), so
    // the mask pass takes its own copy of the value that requirement judges. Emitted by no other
    // variant.
    @location(11) scene_normal: vec3<f32>,
//#endif
}

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @builtin(instance_index) instance_index: u32,
) -> VertexOut {
    let instance = instances[instance_index];
    let run = run_of[instance_index];
    let draw = draws[run];
    var local = position;
    if (draw.modes2.x >= 0) {
        local += zax_deformation(deforms[draw.modes2.x], instance.deform_tile.xyz, position, frame.params.x);
    }

    let scene = zax_place(instance, local);
    var out: VertexOut;
    out.scene = scene.xyz;
    // REQ-SCN-028: the normal is the mesh normal, unchanged by the deformation. The sign is -1
    // for a mirrored placement, whose cofactor matrix points the normal inwards (Q-069).
    out.normal = draw.tilting.z * zax_place_normal(instance, normal);
    out.uv = uv;
    out.run = run;
//#if ZAX_VOXEL_GRID || ZAX_PIXEL_SHADOW
    // The untouched attributes: `position` is the voxel-grid position of REQ-E3D-504 and `normal`
    // the mesh normal there — the face normal in GREEDY and GREEDY_MULTICOLOR, the triangle's
    // flat normal in MARCHING (REQ-E3D-522), which makes it constant over a triangle and so
    // unchanged by the interpolation.
    out.local = position;
    out.local_normal = normal;
//#endif
//#ifdef ZAX_PIXEL_SHADOW
    out.model_row0 = instance.rows[0].xyz;
    out.model_row1 = instance.rows[1].xyz;
    out.model_row2 = instance.rows[2].xyz;
    out.deform_tile = instance.deform_tile.xyz;
//#endif
//#ifdef ZAX_FLOOR_MASK
    // Before the curvature, and after the normal matrix: the scene normal of REQ-SCN-084.
    out.scene_normal = out.normal;
//#endif
//#ifdef ZAX_BEND
    // REQ-SCN-067, applied last: after the animated deformation and after the object's own
    // transform, so on the final position in the scene (REQ-SCN-068). REQ-SCN-068 transports the
    // normal with it. `out.scene` keeps the position **before** the curvature, because
    // REQ-SCN-068 has the clipping of REQ-SCN-036 evaluated there — a tile the margins keep stays
    // visible wherever its bent image lands.
    let placed = zax_bend(scene);
    out.normal = zax_bend_normal(placed.jacobian, out.normal);
    out.bent = placed.scene;
    out.position = zax_clip(frame.view_projection
        * vec4<f32>(placed.scene.x, placed.scene.y, -placed.scene.z, 1.0));
//#else
    out.position = zax_clip(frame.view_projection * vec4<f32>(scene.x, scene.y, -scene.z, 1.0));
//#endif
    return out;
}

//#ifdef ZAX_FLOOR_MASK
// The floor mask of AMD-055 REQ-SCN-084 (shaders/floor_mask.frag): where the reflections of §2.5
// may act at all.
//
// **Why there is a pass at all.** The requirement's definition of a floor surface is the
// conjunction of two tests, and the invariants of §2.5 forbid either from standing alone:
//
//   - the instance's bounding box in the floor plane, before curvature, at least `6 × échelle de
//     scène` in both dimensions — the variant R-s puts the same block at `scale = (1 ; 1 ; 0,5)`
//     beside itself, and the two show the same pixels, at the same depth, with the same normal, so
//     no reconstruction from the depth buffer can tell them apart. That half is decided on the CPU
//     (`frame_plan::FramePlan::mark_floor_surfaces`) and reaches this pass as *which runs are
//     drawn*;
//   - the face's own normal, `+Y ≥ 0,9` in the scene frame before curvature — the variant R-m is
//     the same shape without rotation, so its `xz` box measures 64 × 8 and **passes** the extent
//     test, and not one pixel of its front face may be modified. That half is this entry point.
//
// The vertex stage is the scene's own with `ZAX_FLOOR_MASK` defined, so the mask is laid down by
// exactly the geometry, the animated deformation, the placement and the curvature that drew the
// frame — it cannot drift from the depth it is tested against.

// `style::FLOOR_NORMAL_THRESHOLD`, the "+Y ≥ 0,9" of REQ-SCN-084.
const ZAX_FLOOR_NORMAL_THRESHOLD: f32 = 0.9;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // `style::floor_vertical`: `+Y`, or the image plane's normal (0, 0, -1) under the local camera
    // of REQ-SCN-009 (AMD-055 v1.4, Q-096). Decided once a frame, on the CPU.
    let up = dot(normalize(in.scene_normal), frame.style.yzw);
    return vec4<f32>(step(ZAX_FLOOR_NORMAL_THRESHOLD, up), 0.0, 0.0, 1.0);
}
//#else
//#ifdef ZAX_BACKDROP
// AMD-049 REQ-SCN-075: the backdrop of REQ-SCN-048 lit with the almost-matt reflection model of
// the amendment instead of the plain diffuse term of REQ-SCN-028. The WGSL twin of
// shaders/backdrop.frag, whose CPU twin is `color::backdrop_linear` — and a test compares those
// two, which is what makes this arithmetic checkable rather than merely transcribed.
//
// This is the fragment stage of a **variant of its own**, chosen for the backdrop run alone, so no
// tile fragment ever evaluates any of it and there is no branch on a frame field. It shares the
// scene's vertex stage, which writes more varyings than this stage reads: the backdrop carries one
// flat colour, so the texel coordinate of REQ-E3D-506 is not read here at all — and the
// interpolation variant of AMD-058 therefore does not apply to it, which is why
// `ShaderVariant::backdrop` clears that axis.

// REQ-SCN-075: perceptual roughness 0.99, and the 0.04 a non-metallic surface reflects at normal
// incidence — the same 4 % the diffuse part gives up.
const ZAX_BACKDROP_ROUGHNESS: f32 = 0.99;
const ZAX_BACKDROP_REFLECTANCE: f32 = 0.04;
const ZAX_PI: f32 = 3.14159265358979323846;

fn zax_pow5(value: f32) -> f32 {
    let square = value * value;
    return square * square * value;
}

fn zax_backdrop_fresnel(f90: f32, cosine: f32) -> f32 {
    return 1.0 + (f90 - 1.0) * zax_pow5(1.0 - cosine);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let draw = draws[in.run];
    // REQ-SCN-048: the backdrop is never clipped by the visible rectangle, and it is opaque, so
    // this stage never rejects a fragment — which is what lets a tiled GPU drop what hides behind
    // it early.
    let n = normalize(in.normal);
    let v = normalize(frame.eye.xyz - in.scene);
    let l = normalize(-frame.light[0].xyz);
    // REQ-SCN-075: H = (L + V) normalised, and H = N when L + V = 0 (R2's point 49-8).
    let sum = l + v;
    let h = select(n, normalize(sum), dot(sum, sum) > 0.0);

    let nl = max(dot(n, l), 0.0);
    let nv = abs(dot(n, v));
    let nh = max(dot(n, h), 0.0);
    let lh = max(dot(l, h), 0.0);

    // REQ-SCN-031, as in the ordinary stage: `s` is 1 out of shadow and the strength in it, and it
    // scales the specular term too — the specular term is direct light, and REQ-SCN-075 states
    // there is no environment reflection.
    var shadow = 1.0;
    if (draw.modes.w != 0) {
//#ifdef ZAX_BEND
        let biased = in.bent + n * frame.params.w;
//#else
        let biased = in.scene + n * frame.params.w;
//#endif
        let light = frame.light_view_projection * vec4<f32>(biased.x, biased.y, -biased.z, 1.0);
        let projected = light.xyz / light.w * 0.5 + 0.5;
        if (projected.x >= 0.0 && projected.x <= 1.0
            && projected.y >= 0.0 && projected.y <= 1.0
            && projected.z <= 1.0) {
            // The map's rows run top down here, bottom up in GL: the same texel is 1 - y.
            let side = vec2<f32>(textureDimensions(shadow_map));
            let at = vec2<i32>(min(floor(vec2<f32>(projected.x, 1.0 - projected.y) * side), side - 1.0));
            let stored = textureLoad(shadow_map, at, 0);
            if (projected.z - frame.params.z > stored) {
                shadow = frame.params.y;
            }
        }
    }

    let alpha = ZAX_BACKDROP_ROUGHNESS * ZAX_BACKDROP_ROUGHNESS;

    // The diffuse term.
    let f90 = 0.5 + 2.0 * lh * lh * ZAX_BACKDROP_ROUGHNESS;
    let fd = zax_backdrop_fresnel(f90, nl) * zax_backdrop_fresnel(f90, nv);

    // The specular term.
    let vis = 0.5 / (nl * (nv * (1.0 - alpha) + alpha)
                   + nv * (nl * (1.0 - alpha) + alpha) + 1.0e-5);
    let denominator = nh * nh * (alpha * alpha - 1.0) + 1.0;
    let d = alpha * alpha / (ZAX_PI * denominator * denominator);
    let spec = vis * d * ZAX_PI * nl;
    let f = ZAX_BACKDROP_REFLECTANCE + (1.0 - ZAX_BACKDROP_REFLECTANCE) * zax_pow5(1.0 - lh);

    // AMD-021 R2-009: written linear, like every other colour these shaders produce; the sRGB
    // encode of REQ-SCN-028 is the resolve pass's job. The backdrop is opaque.
    var albedo_linear = zax_to_linear3(draw.flat_alpha.xyz);
//#ifdef ZAX_VOXEL_GRID
    // AMD-055 §3 point 5: the grid modulates the albedo `c` **before** the model below, so that a
    // groove does not darken the specular term — which is why this multiplies `albedo_linear` and
    // not `lit`. The edges are at the scene coordinates that are multiples of `N × scene scale`,
    // so the position is `in.scene`, before the curvature; the normal of a box face is also its
    // scene normal, the placement being a scale and a translation with no rotation.
    albedo_linear *= zax_voxel_grid(in.scene, normalize(in.local_normal), frame.style.x);
//#endif
    let lit = albedo_linear * (1.0 - ZAX_BACKDROP_REFLECTANCE)
            * (vec3<f32>(frame.light_ambient.w) + frame.light_ambient.xyz * (shadow * fd * nl))
        + frame.light_ambient.xyz * (shadow * spec * f);
    return vec4<f32>(min(lit, vec3<f32>(1.0)), 1.0);
}
//#else

// Lot SCALING: a texel of the direct texture, clamped to its edges.
fn zax_picture_texel(draw: Draw, at: vec2<f32>) -> vec4<f32> {
    let last = vec2<i32>(draw.texture.xy) - vec2<i32>(1);
    return zax_color_texel(draw, clamp(vec2<i32>(at), vec2<i32>(0), last));
}

// The share of the console rows' lower halves in the screen pixel spanning rows `a` to `b`, as
// `zaxLowerHalves` in scene.frag.
fn zax_lower_halves(a: f32, b: f32) -> f32 {
    let up_to = floor(b) * 0.5 + max(fract(b) - 0.5, 0.0);
    let below = floor(a) * 0.5 + max(fract(a) - 0.5, 0.0);
    return (up_to - below) / max(b - a, 1e-5);
}

// The scanlines over the linear colour `c` of the 2D picture (`modes2.w` bit 3), as the NES Mini
// preset draws them; as `zaxScanlines` in scene.frag.
// Lot SCANLINES: the other shapes (`modes2.w` bits 5 to 8, scene::SCANLINES_*), as
// `zaxScanlines` in scene.frag.
fn zax_scanlines(c: vec3<f32>, y: f32, footprint: f32, shape: i32, px: vec2<f32>,
                 texture_height: f32) -> vec3<f32> {
    let t = zax_to_srgb3(c);
    if (shape == 4) {
        let dark = zax_lower_halves(y - 0.5 * footprint, y + 0.5 * footprint);
        return c * mix(1.0, 0.06, dark);
    }
    if (shape < 1 || shape > 10) {
        let dark = zax_lower_halves(y - 0.5 * footprint, y + 0.5 * footprint);
        let high = (1.15 - 0.2 * t) * t;
        let low = (0.85 + 0.1 * t) * t;
        return zax_to_linear3(clamp(mix(high, low, vec3<f32>(dark)), vec3<f32>(0.0), vec3<f32>(1.0)));
    }
    var weight = vec3<f32>(0.0);
    for (var k = 0; k < 4; k = k + 1) {
        let at = y + footprint * (f32(k) * 0.25 - 0.375);
        weight = weight + zax_scanline_weight(shape, fract(at), t);
    }
    if (shape >= 5) {
        weight = weight * zax_mask(shape, px, texture_height / max(footprint, 1e-5));
    }
    return clamp(c * weight * 0.25, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Lot SCANLINES: the phosphor mask of a television set (shapes 5 to 10) at the screen pixel
// `px`, the picture `height` screen pixels high, as `zaxMask` in scene.frag.
fn zax_mask(shape: i32, px: vec2<f32>, height: f32) -> vec3<f32> {
    var kind = 0;
    if (shape == 7) {
        kind = 1;
    } else if (shape >= 8) {
        kind = 2;
    }
    var tvl = 600.0;
    if (shape == 7) {
        tvl = 800.0;
    } else if (shape == 10) {
        tvl = 300.0;
    }
    let triad = floor(height * 1.67 / tvl + 0.5);
    if (triad < 2.0) {
        return vec3<f32>(1.0);
    }
    var dim = 0.45;
    if (kind == 1) {
        dim = 0.4;
    }
    var x = floor(px.x);
    let y = floor(px.y);
    let column = floor(x / triad);
    if (kind == 1) {
        let row_height = max(2.0, floor(triad * 0.67 + 0.5));
        x = x + zax_fmod(floor(y / row_height), 2.0) * floor(triad * 0.5);
    }
    var mask = vec3<f32>(dim);
    let phase = zax_fmod(x, triad);
    var average = (1.0 + 2.0 * dim) / 3.0;
    if (triad == 2.0) {
        if (phase < 1.0) {
            mask = vec3<f32>(1.0, dim, 1.0);
        } else {
            mask = vec3<f32>(dim, 1.0, dim);
        }
        average = (2.0 + dim) / 3.0 * 0.5 + (1.0 + 2.0 * dim) / 3.0 * 0.5;
    } else {
        let channel = i32(floor(phase * 3.0 / triad));
        if (channel == 0) {
            mask.r = 1.0;
        } else if (channel == 1) {
            mask.g = 1.0;
        } else {
            mask.b = 1.0;
        }
    }
    if (kind == 2) {
        let cell = triad + 1.0;
        let shifted = y + zax_fmod(column, 2.0) * floor(cell * 0.5);
        if (zax_fmod(shifted, cell) < 1.0) {
            mask = mask * 0.5;
        }
        average = average * (cell - 0.5) / cell;
    }
    return mask * mix(1.0, 1.0 / average, 0.75);
}

// GLSL's `mod` (the sign of `b`), which WGSL's `%` is not for negative values.
fn zax_fmod(a: f32, b: f32) -> f32 {
    return a - b * floor(a / b);
}

// Lot SCANLINES: the weight of a shaped scanline at `p` (0 at the top of the console row, 1 at
// its bottom) over the sRGB colour `t`, as `zaxScanlineWeight` in scene.frag.
fn zax_scanline_weight(shape: i32, p: f32, t: vec3<f32>) -> vec3<f32> {
    let f = p - 0.5;
    if (shape == 1) {
        let s = sin(3.14159265 * p);
        return vec3<f32>(mix(0.65, 1.0, s * s) / 0.825);
    }
    if (shape == 2) {
        let sigma = mix(vec3<f32>(0.16), vec3<f32>(0.30), t);
        return exp(-0.5 * (f * f) / (sigma * sigma)) * 1.5;
    }
    if (shape == 3) {
        return vec3<f32>(exp2(-14.0 * f * f) * 1.5);
    }
    var tv = vec3<f32>(1.0, 1.1, 0.85);
    if (shape == 5) {
        tv = vec3<f32>(0.25, 0.40, 0.15);
    } else if (shape == 6) {
        tv = vec3<f32>(0.55, 0.90, 0.13);
    } else if (shape == 7) {
        tv = vec3<f32>(0.20, 0.75, 1.00);
    } else if (shape == 8) {
        tv = vec3<f32>(0.20, 1.05, 0.30);
    } else if (shape == 9) {
        tv = vec3<f32>(0.65, 0.90, 0.50);
    }
    let width = mix(vec3<f32>(tv.x), vec3<f32>(tv.y), t);
    let u = clamp(abs(f) * 2.0 / width, vec3<f32>(0.0), vec3<f32>(1.0));
    let a = tv.z * t;
    let v = 1.0 - u;
    let beam = v * v * v + 3.0 * v * v * u + 3.0 * v * u * u * a;
    let average = min(vec3<f32>(1.0), width * (2.0 + a) * 0.25);
    let gain = clamp(mix(vec3<f32>(1.0), 1.0 / average, 0.6), vec3<f32>(1.0), vec3<f32>(1.8));
    return beam * gain;
}

// The Robidoux Soft cubic (a Mitchell-Netravali filter, B = 0.6796, C = 0.1602) at the distance
// `x` in texels, as `zaxRobidouxSoft` in scene.frag.
fn zax_robidoux_soft(distance: f32) -> f32 {
    let b = 0.67962275898295921;
    let c = 0.1601886205085204;
    let x = abs(distance);
    if (x < 1.0) {
        return ((12.0 - 9.0 * b - 6.0 * c) * x * x * x + (-18.0 + 12.0 * b + 6.0 * c) * x * x
            + (6.0 - 2.0 * b)) / 6.0;
    }
    if (x < 2.0) {
        return ((-b - 6.0 * c) * x * x * x + (6.0 * b + 30.0 * c) * x * x
            + (-12.0 * b - 48.0 * c) * x + (8.0 * b + 24.0 * c)) / 6.0;
    }
    return 0.0;
}

// The direct texture at `uv` (texels) blended between its four nearest texels: by their distance
// in bilinear (`modes2.w` = 2), only across the screen pixel that straddles two of them in
// sharp-bilinear (1), `footprint` being the texels one screen pixel spans. A left-out texel
// (interop::HIDDEN_PIXEL) among the four keeps the nearest one, which the caller discards. As
// `zaxFilteredPicture` in scene.frag.
fn zax_filtered_picture(draw: Draw, uv: vec2<f32>, footprint: vec2<f32>, nearest: vec2<i32>) -> vec4<f32> {
    let p = uv - vec2<f32>(0.5);
    let base = floor(p);
    var f = p - base;
    // Every blend in linear light (gamma-aware), given back in sRGB, as scene.frag.
    if ((draw.modes2.w & 7) == 4) {
        var sum = vec3<f32>(0.0);
        var total = 0.0;
        for (var j = -1; j <= 2; j++) {
            let wy = zax_robidoux_soft(f32(j) - f.y);
            for (var i = -1; i <= 2; i++) {
                let t = zax_picture_texel(draw, base + vec2<f32>(f32(i), f32(j)));
                if (t.a == 0.0) {
                    return zax_color_texel(draw, nearest);
                }
                let w = wy * zax_robidoux_soft(f32(i) - f.x);
                sum += zax_to_linear3(t.rgb) * w;
                total += w;
            }
        }
        let own = zax_color_texel(draw, nearest);
        return vec4<f32>(zax_to_srgb3(clamp(sum / max(total, 1e-5), vec3<f32>(0.0), vec3<f32>(1.0))),
                         own.a);
    }
    if ((draw.modes2.w & 7) == 1) {
        f = clamp((f - vec2<f32>(0.5)) / max(footprint, vec2<f32>(1e-5)) + vec2<f32>(0.5),
                  vec2<f32>(0.0), vec2<f32>(1.0));
    } else if ((draw.modes2.w & 7) == 3) {
        // Sharp rows, soft columns (scene.frag): rows enlarged nearest up to 3 times, blended.
        let factor = clamp(ceil(1.0 / max(footprint.y, 1e-5)), 1.0, 3.0);
        f.y = clamp((f.y - 0.5) * factor + 0.5, 0.0, 1.0);
    }
    let a = zax_picture_texel(draw, base);
    let b = zax_picture_texel(draw, base + vec2<f32>(1.0, 0.0));
    let c = zax_picture_texel(draw, base + vec2<f32>(0.0, 1.0));
    let d = zax_picture_texel(draw, base + vec2<f32>(1.0, 1.0));
    if (min(min(a.a, b.a), min(c.a, d.a)) == 0.0) {
        return zax_color_texel(draw, nearest);
    }
    let blended = mix(mix(zax_to_linear3(a.rgb), zax_to_linear3(b.rgb), f.x),
                      mix(zax_to_linear3(c.rgb), zax_to_linear3(d.rgb), f.x), f.y);
    return vec4<f32>(zax_to_srgb3(blended), mix(mix(a.a, b.a, f.x), mix(c.a, d.a, f.x), f.y));
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let draw = draws[in.run];
    // Lot SCALING: the texels one screen pixel spans, taken in uniform control flow, before any
    // discard (a derivative).
    let picture_footprint = fwidth(vec2<f32>(
        in.uv.x * draw.tilting.x + draw.texture.z * draw.texture.x,
        in.uv.y * draw.tilting.y + draw.texture.w * draw.texture.y));
    // REQ-SCN-036: a fragment whose scene (x, y) leaves R is dropped, whatever its depth.
    let rect = frame.clip_rect;
    if (draw.modes.z != 0 && (in.scene.x < rect.x || in.scene.x > rect.z
                           || in.scene.y < rect.y || in.scene.y > rect.w)) {
        discard;
    }

    var albedo: vec3<f32>;
    var texel_alpha = 1.0;
    let color_mode = draw.modes.x;
    if (color_mode == 2) {
        albedo = draw.flat_alpha.xyz;
    } else {
        // REQ-E3D-563: nearest neighbour, no mipmap, texel coordinates taken modulo the
        // texture size.
        let size = draw.texture.xy;
        let uv = vec2<f32>(
            in.uv.x * draw.tilting.x + draw.texture.z * size.x,
            in.uv.y * draw.tilting.y + draw.texture.w * size.y);
        let texel = vec2<i32>(zax_mod(floor(uv), size));
        if (color_mode == 0) {
            // REQ-SCN-034: the index selects 4 * P + (t mod 4) in the frame palette.
            let value = zax_index_texel(draw, texel);
            let entry = clamp(draw.modes.y, 0, 15) * 4 + i32(value & 3u);
            albedo = textureLoad(palette, vec2<i32>(entry, 0), 0).rgb;
        } else {
            var direct: vec4<f32>;
            if ((draw.modes2.w & 7) == 0) {
                direct = zax_color_texel(draw, texel);
            } else {
                direct = zax_filtered_picture(draw, uv, picture_footprint, texel);
            }
            // A pixel of the 2D picture left out (interop::HIDDEN_PIXEL) is not drawn.
            if (direct.a == 0.0) {
                discard;
            }
            albedo = direct.rgb;
            if ((draw.modes2.w & 8) != 0) {
                albedo = zax_to_srgb3(zax_scanlines(zax_to_linear3(direct.rgb), uv.y,
                                                    picture_footprint.y,
                                                    (draw.modes2.w >> 5u) & 15, in.position.xy,
                                                    draw.texture.y));
            }
            texel_alpha = direct.a;
        }
    }

    // The albedo, linear. The OpenGL path reads the indexed albedo from an already-linear palette
    // and this one linearises per fragment (its `ZAX_SRGB_PALETTE` variant), which is why the
    // conversion is here rather than at the three places the albedo is read.
    var albedo_linear = zax_to_linear3(albedo);
//#ifdef ZAX_VOXEL_GRID
    // REQ-SCN-081: the grid modulates the **albedo**, before any lighting calculation
    // (REQ-SCN-028) — so on the linear albedo, as `scene.frag` does it. For a tile the position
    // is the one in the mesh's local frame; for the backdrop (colour mode 2) it is the scene
    // position of REQ-SCN-081's second paragraph. The test is uniform over a whole draw, not a
    // per-fragment switch between having the effect and not having it: that one is the variant.
    albedo_linear *= zax_voxel_grid(
        select(in.local, in.scene, color_mode == 2),
        normalize(in.local_normal),
        frame.style.x);
//#endif

    let n = normalize(in.normal);
    let l = normalize(-frame.light[i32(draw.tilting.w)].xyz);
    let ndl = max(0.0, dot(n, l));

    var shadow = 1.0;
    if (draw.modes.w != 0) {
        // REQ-SCN-031: a normal offset and a depth bias of about 0.02 unit.
        // REQ-SCN-068: the shadow map holds the **bent** geometry, so the lookup starts from the
        // bent position; without the variant there is only the one position.
//#ifdef ZAX_BEND
        var biased = in.bent + n * frame.params.w;
//#else
        var biased = in.scene + n * frame.params.w;
//#endif
//#ifdef ZAX_PIXEL_SHADOW
        // REQ-SCN-082: on an opaque **tile**, the shadow is read at the centre of the fragment's
        // voxel instead. The bias and the normal offset of REQ-SCN-031 are applied to that
        // displaced point and not to the fragment, or the shadow acne REQ-SCN-031 avoids comes
        // back (REQ-SCN-082, Notes). Colour mode 2 is the backdrop, which the requirement leaves
        // alone ("sans objet sur le backdrop"); the test reads the run's own block, constant over
        // the whole draw, as the grid's is. The HUD and the transparent objects carry
        // `modes.w` = 0, so they are already out.
        if (color_mode != 2) {
            biased = zax_voxel_shadow_point(
                draw,
                in.scene,
                in.local,
                normalize(in.local_normal),
                in.model_row0,
                in.model_row1,
                in.model_row2,
                in.deform_tile,
                frame.params.x) + n * frame.params.w;
        }
//#endif
        let light = frame.light_view_projection * vec4<f32>(biased.x, biased.y, -biased.z, 1.0);
        let projected = light.xyz / light.w * 0.5 + 0.5;
        if (projected.x >= 0.0 && projected.x <= 1.0
            && projected.y >= 0.0 && projected.y <= 1.0
            && projected.z <= 1.0) {
            // The map's rows run top down here, bottom up in GL: the same texel is 1 - y.
            let side = vec2<f32>(textureDimensions(shadow_map));
            let at = vec2<i32>(min(floor(vec2<f32>(projected.x, 1.0 - projected.y) * side), side - 1.0));
            let stored = textureLoad(shadow_map, at, 0);
            if (projected.z - frame.params.z > stored) {
                shadow = frame.params.y;
            }
        }
    }

    // REQ-SCN-028: albedo_lin * (ambient_lin + max(0, N.L) * light_lin * S).
    var lit = albedo_linear * (vec3<f32>(frame.light_ambient.w) + ndl * frame.light_ambient.xyz * shadow);
    // The 2D picture keeps the palette's colours, unlit (`modes2.w` bit 4), as scene.frag.
    if ((draw.modes2.w & 16) != 0) {
        lit = albedo_linear;
    }
    return vec4<f32>(min(lit, vec3<f32>(1.0)), draw.flat_alpha.w * texel_alpha);
}
//#endif
//#endif
