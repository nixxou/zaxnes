in vec3 vScene;
in vec3 vNormal;
// ZAX_CENTROID (AMD-058): the qualifier of scene.vert, which the two stages must agree on.
#ifdef ZAX_CENTROID
centroid in vec2 vUv;
#else
in vec2 vUv;
#endif
out vec4 oColor;

// ZAX_BEND: the bent position of the vertex (REQ-SCN-067). The shadow map holds the bent
// geometry (REQ-SCN-068), so the lookup has to be made at the bent position; the clipping of
// REQ-SCN-036 keeps reading vScene, the position before the curvature.
#ifdef ZAX_BEND
in vec3 vBent;
#endif

// AMD-055 REQ-SCN-081, REQ-SCN-082: the position and the normal in the mesh's local frame, the
// declarations of scene.vert.
#if defined(ZAX_VOXEL_GRID) || defined(ZAX_PIXEL_SHADOW)
in vec3 vLocal;
in vec3 vLocalNormal;
#endif

// AMD-055 REQ-SCN-082: the placement of scene.vert, which the two stages must agree on.
#ifdef ZAX_PIXEL_SHADOW
flat in mat3 vModelLinear;
flat in vec3 vDeformTile;
#endif

// 0 = indexed atlas, 1 = direct colour atlas, 2 = flat colour (backdrop).
uniform int uColorMode;
uniform usampler2D uIndexTexture;
uniform sampler2D uColorTexture;
uniform sampler2D uPalette;
// The same palette, linear (gl/linear_palette.rs); ZAX_SRGB_PALETTE linearises uPalette
// per fragment instead.
uniform sampler2D uLinearPalette;
uniform int uPaletteTable;
uniform vec2 uTextureSize;
uniform vec2 uTexOffset;
uniform vec2 uTexTilting;
uniform vec3 uFlatColor;

uniform int uClip;
uniform vec4 uClipRect;

uniform vec3 uLightDirection;
uniform vec3 uLightLinear;
uniform float uAmbient;
uniform float uAlpha;

uniform int uReceiveShadow;
uniform sampler2D uShadowMap;
uniform mat4 uLightViewProjection;
uniform float uShadowBias;
uniform float uNormalOffset;
uniform float uShadowStrength;

// Lot SCALING: how a direct texture is read, 0 nearest (every item but the 2D picture), 1
// sharp-bilinear, 2 bilinear, 3 sharp rows and soft columns, 4 Robidoux Soft (scene::PICTURE_*),
// in its 3 low bits; bit 3 the scanlines, bit 4 unlit: scene::picture_code.
uniform int uPictureFilter;

// The share of the console rows' lower halves in the screen pixel spanning rows `a` to `b`
// (texels): the exact coverage of the light scanlines, so that they keep an even pattern at any
// scale and the same value on both triangles of the picture.
float zaxLowerHalves(float a, float b)
{
    float upTo = floor(b) * 0.5 + max(fract(b) - 0.5, 0.0);
    float from = floor(a) * 0.5 + max(fract(a) - 0.5, 0.0);
    return (upTo - from) / max(b - a, 1e-5);
}

// Lot SCANLINES (owner request, 2026-12-19): the weight of a shaped scanline at `p` (0 at the
// top of the console row, 1 at its bottom) over the sRGB colour `t`, applied to the linear
// colour. Own formulas after the shapes of the slang shaders: 1 a sine of constant depth
// (scanlines-sine-abs, zfast-crt), 2 a Gaussian beam wider on bright colours (crt-geom), 3 a
// sharp exponential beam (crt-lottes's hard scan), 5 to 10 a television set: a beam whose width
// goes from a dark to a bright value with the colour and whose edge is a cubic (the widths and
// attacks of the Sony Megatron presets: PVM 20L4, PVM 2730, JVC TM-H1950CG, JVC D series,
// Bang & Olufsen MX8000, AEG CTV 4800). Each gives back part of the light the gaps take.
vec3 zaxScanlineWeight(int shape, float p, vec3 t)
{
    float f = p - 0.5;
    if (shape == 1)
    {
        float s = sin(3.14159265 * p);
        return vec3(mix(0.65, 1.0, s * s) / 0.825);
    }
    if (shape == 2)
    {
        vec3 sigma = mix(vec3(0.16), vec3(0.30), t);
        return exp(-0.5 * (f * f) / (sigma * sigma)) * 1.5;
    }
    if (shape == 3)
    {
        return vec3(exp2(-14.0 * f * f) * 1.5);
    }
    vec3 tv = vec3(1.0, 1.1, 0.85);
    if (shape == 5)
    {
        tv = vec3(0.25, 0.40, 0.15);
    }
    else if (shape == 6)
    {
        tv = vec3(0.55, 0.90, 0.13);
    }
    else if (shape == 7)
    {
        tv = vec3(0.20, 0.75, 1.00);
    }
    else if (shape == 8)
    {
        tv = vec3(0.20, 1.05, 0.30);
    }
    else if (shape == 9)
    {
        tv = vec3(0.65, 0.90, 0.50);
    }
    vec3 width = mix(vec3(tv.x), vec3(tv.y), t);
    vec3 u = clamp(abs(f) * 2.0 / width, 0.0, 1.0);
    vec3 a = tv.z * t;
    vec3 v = 1.0 - u;
    vec3 beam = v * v * v + 3.0 * v * v * u + 3.0 * v * u * u * a;
    vec3 average = min(vec3(1.0), width * (2.0 + a) * 0.25);
    vec3 gain = clamp(mix(vec3(1.0), 1.0 / average, 0.6), 1.0, 1.8);
    return beam * gain;
}

// Lot SCANLINES (owner request, 2026-12-19): the phosphor mask of a television set (shapes 5 to
// 10) at the screen pixel `px`, the picture `height` screen pixels high: an aperture grille (the
// Sony PVMs), a shadow mask (the JVC TM-H1950CG) or a slot mask (the JVC D series, the Bang &
// Olufsen, the AEG), with each set's density in TV lines (the screen types and resolutions of
// the Sony Megatron presets). A triad is a whole number of screen pixels, about 3 for 600 TVL on
// a 1080-pixel picture, so the pattern never beats against the screen; under 2 pixels there is
// no mask. Two pixels draw magenta and green. Own formulas; part of the light the mask takes is
// given back.
vec3 zaxMask(int shape, vec2 px, float height)
{
    int type = shape == 7 ? 1 : (shape >= 8 ? 2 : 0);
    float tvl = shape == 7 ? 800.0 : (shape == 10 ? 300.0 : 600.0);
    float triad = floor(height * 1.67 / tvl + 0.5);
    if (triad < 2.0)
    {
        return vec3(1.0);
    }
    float dim = type == 1 ? 0.4 : 0.45;
    float x = floor(px.x);
    float y = floor(px.y);
    float column = floor(x / triad);
    if (type == 1)
    {
        // The dots of a shadow mask: each row of triads shifted by half a triad.
        float rowHeight = max(2.0, floor(triad * 0.67 + 0.5));
        x += mod(floor(y / rowHeight), 2.0) * floor(triad * 0.5);
    }
    vec3 mask = vec3(dim);
    float phase = mod(x, triad);
    float average = (1.0 + 2.0 * dim) / 3.0;
    if (triad == 2.0)
    {
        mask = phase < 1.0 ? vec3(1.0, dim, 1.0) : vec3(dim, 1.0, dim);
        average = (2.0 + dim) / 3.0 * 0.5 + (1.0 + 2.0 * dim) / 3.0 * 0.5;
    }
    else
    {
        int channel = int(floor(phase * 3.0 / triad));
        if (channel == 0)
        {
            mask.r = 1.0;
        }
        else if (channel == 1)
        {
            mask.g = 1.0;
        }
        else
        {
            mask.b = 1.0;
        }
    }
    if (type == 2)
    {
        // The slots: one dark pixel row in each cell, every other column of triads shifted.
        float cell = triad + 1.0;
        float shifted = y + mod(column, 2.0) * floor(cell * 0.5);
        if (mod(shifted, cell) < 1.0)
        {
            mask *= 0.5;
        }
        average *= (cell - 0.5) / cell;
    }
    return mask * mix(1.0, 1.0 / average, 0.75);
}

// Lot SCALING (owner request, 2026-11-28): the scanlines over the linear colour `c` of the 2D
// picture at row `y` (texels), a screen pixel spanning `footprint` rows, as the NES Mini preset
// draws them (its formula on the sRGB colour, intensity 0.15): the lower half of each console
// row darkened and the upper one brightened, both less on a bright colour.
vec3 zaxScanlines(vec3 c, float y, float footprint)
{
    if ((uPictureFilter & 8) == 0)
    {
        return c;
    }
    // Lot SCANLINES (owner request, 2026-12-19): the shape in bits 5 to 8 (scene::SCANLINES_*).
    int shape = (uPictureFilter >> 5) & 15;
    vec3 t = zaxToSrgb3(c);
    if (shape == 4)
    {
        // Black: the lower half of each console row nearly black, as the line doublers draw it.
        float black = zaxLowerHalves(y - 0.5 * footprint, y + 0.5 * footprint);
        return c * mix(1.0, 0.06, black);
    }
    if (shape < 1 || shape > 10)
    {
        float dark = zaxLowerHalves(y - 0.5 * footprint, y + 0.5 * footprint);
        vec3 high = (1.15 - 0.2 * t) * t;
        vec3 low = (0.85 + 0.1 * t) * t;
        return zaxToLinear3(clamp(mix(high, low, dark), 0.0, 1.0));
    }
    // The beam shapes, sampled four times across the screen pixel so that they do not shimmer
    // when a screen pixel spans a good share of a console row.
    vec3 weight = vec3(0.0);
    for (int k = 0; k < 4; k++)
    {
        float at = y + footprint * (float(k) * 0.25 - 0.375);
        weight += zaxScanlineWeight(shape, fract(at), t);
    }
    if (shape >= 5)
    {
        weight *= zaxMask(shape, gl_FragCoord.xy, uTextureSize.y / max(footprint, 1e-5));
    }
    return clamp(c * weight * 0.25, 0.0, 1.0);
}

// A texel of the direct texture, clamped to its edges.
vec4 zaxPictureTexel(vec2 at)
{
    ivec2 last = ivec2(uTextureSize) - ivec2(1);
    return texelFetch(uColorTexture, clamp(ivec2(at), ivec2(0), last), 0);
}

// The Robidoux Soft cubic (a Mitchell-Netravali filter, B = 0.6796, C = 0.1602) at the distance
// `x` in texels: its weight, over two texels each side.
float zaxRobidouxSoft(float x)
{
    const float B = 0.67962275898295921;
    const float C = 0.1601886205085204;
    x = abs(x);
    if (x < 1.0)
    {
        return ((12.0 - 9.0 * B - 6.0 * C) * x * x * x + (-18.0 + 12.0 * B + 6.0 * C) * x * x
            + (6.0 - 2.0 * B)) / 6.0;
    }
    if (x < 2.0)
    {
        return ((-B - 6.0 * C) * x * x * x + (6.0 * B + 30.0 * C) * x * x
            + (-12.0 * B - 48.0 * C) * x + (8.0 * B + 24.0 * C)) / 6.0;
    }
    return 0.0;
}

// The direct texture at `uv` (texels) blended between its four nearest texels: by their
// distance in bilinear, only across the screen pixel that straddles two of them in
// sharp-bilinear, `footprint` being the texels one screen pixel spans. A left-out texel
// (interop::HIDDEN_PIXEL) among the four keeps the nearest one, which the caller discards.
vec4 zaxFilteredPicture(vec2 uv, vec2 footprint, ivec2 nearestTexel)
{
    vec2 p = uv - 0.5;
    vec2 base = floor(p);
    vec2 f = p - base;
    // Every blend is made in linear light (gamma-aware), then given back in sRGB: blended in
    // sRGB, a mix of two colours comes out too dark (black and white: 21 % of the light).
    if ((uPictureFilter & 7) == 4)
    {
        // Robidoux Soft: the 4 x 4 texels around, weighted by the cubic each way.
        vec3 sum = vec3(0.0);
        float total = 0.0;
        for (int j = -1; j <= 2; j++)
        {
            float wy = zaxRobidouxSoft(float(j) - f.y);
            for (int i = -1; i <= 2; i++)
            {
                vec4 t = zaxPictureTexel(base + vec2(float(i), float(j)));
                if (t.a == 0.0)
                {
                    return texelFetch(uColorTexture, nearestTexel, 0);
                }
                float w = wy * zaxRobidouxSoft(float(i) - f.x);
                sum += zaxToLinear3(t.rgb) * w;
                total += w;
            }
        }
        vec4 own = texelFetch(uColorTexture, nearestTexel, 0);
        return vec4(zaxToSrgb3(clamp(sum / max(total, 1e-5), 0.0, 1.0)), own.a);
    }
    if ((uPictureFilter & 7) == 1)
    {
        f = clamp((f - 0.5) / max(footprint, vec2(1e-5)) + 0.5, 0.0, 1.0);
    }
    else if ((uPictureFilter & 7) == 3)
    {
        // Sharp rows, soft columns: the rows enlarged nearest by a whole factor (as many times
        // as the screen enlarges them, at most 3), then everything blended bilinearly: a row
        // edge blends over 1 / factor of a row, a column over the whole column.
        float factor = clamp(ceil(1.0 / max(footprint.y, 1e-5)), 1.0, 3.0);
        f.y = clamp((f.y - 0.5) * factor + 0.5, 0.0, 1.0);
    }
    vec4 a = zaxPictureTexel(base);
    vec4 b = zaxPictureTexel(base + vec2(1.0, 0.0));
    vec4 c = zaxPictureTexel(base + vec2(0.0, 1.0));
    vec4 d = zaxPictureTexel(base + vec2(1.0, 1.0));
    if (min(min(a.a, b.a), min(c.a, d.a)) == 0.0)
    {
        return texelFetch(uColorTexture, nearestTexel, 0);
    }
    vec3 blended = mix(mix(zaxToLinear3(a.rgb), zaxToLinear3(b.rgb), f.x),
                       mix(zaxToLinear3(c.rgb), zaxToLinear3(d.rgb), f.x), f.y);
    return vec4(zaxToSrgb3(blended), mix(mix(a.a, b.a, f.x), mix(c.a, d.a, f.x), f.y));
}

void main()
{
    // Lot SCALING: the texels one screen pixel spans, taken before any discard (a derivative).
    vec2 pictureFootprint = fwidth(vec2(
        vUv.x * uTexTilting.x + uTexOffset.x * uTextureSize.x,
        vUv.y * uTexTilting.y + uTexOffset.y * uTextureSize.y));

    // REQ-SCN-036: a fragment whose scene (x, y) leaves R is dropped, whatever its depth.
    // ZAX_SOLID: the variant for the opaque draws that neither clip nor read a colour texture,
    // the two cases that discard. A shader that may discard keeps a tiled GPU (Mali) from
    // dropping the fragments hidden behind it early.
#ifndef ZAX_SOLID
    if (uClip != 0 && (vScene.x < uClipRect.x || vScene.x > uClipRect.z
                    || vScene.y < uClipRect.y || vScene.y > uClipRect.w))
    {
        discard;
    }
#endif

    // The albedo, linear: the indexed one comes linearised from uLinearPalette.
    vec3 albedoLinear;
    float texelAlpha = 1.0;
    if (uColorMode == 2)
    {
        albedoLinear = zaxToLinear3(uFlatColor);
    }
    else
    {
        // REQ-E3D-563: nearest neighbour, no mipmap, texel coordinates taken modulo
        // the texture size.
        vec2 uv = vec2(
            vUv.x * uTexTilting.x + uTexOffset.x * uTextureSize.x,
            vUv.y * uTexTilting.y + uTexOffset.y * uTextureSize.y);
        ivec2 texel = ivec2(mod(floor(uv), uTextureSize));
        if (uColorMode == 0)
        {
            // REQ-SCN-034: the index selects 4 * P + (t mod 4) in the frame palette.
            uint value = texelFetch(uIndexTexture, texel, 0).r;
            int entry = clamp(uPaletteTable, 0, 15) * 4 + int(value & 3u);
#ifdef ZAX_SRGB_PALETTE
            albedoLinear = zaxToLinear3(texelFetch(uPalette, ivec2(entry, 0), 0).rgb);
#else
            albedoLinear = texelFetch(uLinearPalette, ivec2(entry, 0), 0).rgb;
#endif
        }
        else
        {
            vec4 direct = (uPictureFilter & 7) == 0
                ? texelFetch(uColorTexture, texel, 0)
                : zaxFilteredPicture(uv, pictureFootprint, texel);
            // A pixel of the 2D picture left out (interop::HIDDEN_PIXEL) is not drawn.
#ifndef ZAX_SOLID
            if (direct.a == 0.0)
            {
                discard;
            }
#endif
            albedoLinear = zaxScanlines(zaxToLinear3(direct.rgb), uv.y, pictureFootprint.y);
            texelAlpha = direct.a;
        }
    }

#ifdef ZAX_VOXEL_GRID
    // REQ-SCN-081: the grid modulates the **albedo**, before any lighting calculation
    // (REQ-SCN-028). For a tile the position is the one in the mesh's local frame; for the
    // backdrop — colour mode 2, which only reaches this shader when `render.backdrop_lighting`
    // is off, since otherwise backdrop.frag draws it — it is the scene position of REQ-SCN-081's
    // second paragraph. The test is uniform over a whole draw, not a per-fragment switch between
    // having the effect and not having it: that one is the #define.
    albedoLinear *= zaxVoxelGrid(uColorMode == 2 ? vScene : vLocal,
        normalize(vLocalNormal), uVoxelCell);
#endif

    vec3 n = normalize(vNormal);
    vec3 l = normalize(-uLightDirection);
    float ndl = max(0.0, dot(n, l));

    float shadow = 1.0;
    if (uReceiveShadow != 0)
    {
        // REQ-SCN-031: a normal offset and a depth bias of about 0.02 unit.
#ifdef ZAX_BEND
        vec3 biased = vBent + n * uNormalOffset;
#else
        vec3 biased = vScene + n * uNormalOffset;
#endif
#ifdef ZAX_PIXEL_SHADOW
        // REQ-SCN-082: on an opaque **tile**, the shadow is read at the centre of the fragment's
        // voxel instead. The bias and the normal offset of REQ-SCN-031 are applied to that
        // displaced point and not to the fragment, or the shadow acne REQ-SCN-031 avoids comes
        // back (REQ-SCN-082, Notes). Colour mode 2 is the backdrop drawn through this shader —
        // `render.backdrop_lighting` off — which the requirement leaves alone ("sans objet sur le
        // backdrop"); the test is a uniform, constant over the whole draw, as the grid's is. The
        // HUD and the transparent objects carry `uReceiveShadow` = 0, so they are already out.
        if (uColorMode != 2)
        {
            biased = zaxVoxelShadowPoint(vScene, vLocal, normalize(vLocalNormal), vModelLinear,
                vDeformTile) + n * uNormalOffset;
        }
#endif
        vec4 light = uLightViewProjection * vec4(biased.x, biased.y, -biased.z, 1.0);
        vec3 projected = light.xyz / light.w * 0.5 + 0.5;
        if (projected.x >= 0.0 && projected.x <= 1.0
            && projected.y >= 0.0 && projected.y <= 1.0
            && projected.z <= 1.0)
        {
            float stored = texture(uShadowMap, projected.xy).r;
            if (projected.z - uShadowBias > stored)
            {
                shadow = uShadowStrength;
            }
        }
    }

    // REQ-SCN-028: albedo_lin * (ambient_lin + max(0, N.L) * light_lin * S).
    // R2-009: written linear, so that the blending of REQ-SCN-040 is linear too.
    vec3 lit = albedoLinear * (vec3(uAmbient) + ndl * uLightLinear * shadow);
    // Lot SCALING (owner remark, 2026-11-28): the 2D picture keeps the palette's colours, unlit
    // (lit, it came out about 11 % darker than the backdrop around it).
    if ((uPictureFilter & 16) != 0)
    {
        lit = albedoLinear;
    }
    oColor = vec4(min(lit, vec3(1.0)), uAlpha * texelAlpha);
}
