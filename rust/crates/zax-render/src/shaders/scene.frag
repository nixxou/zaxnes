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
// in its 3 low bits; bits 3-4 the scanlines (0 none, 1 light, 2 TV), bits 5-6 their strength
// (0 light, 1 medium, 2 strong): scene::picture_code.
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

// Lot SCALING (owner request, 2026-11-28): the scanlines over the linear colour `c` of the 2D
// picture at row `y` (texels), a screen pixel spanning `footprint` rows. Light: the lower half of
// each console row darkened, the upper one a little brighter (as the NES Mini preset). TV: each
// row a beam, bell-shaped, wider on a bright colour, dark between the beams.
vec3 zaxScanlines(vec3 c, float y, float footprint)
{
    int kind = (uPictureFilter >> 3) & 3;
    float level = float((uPictureFilter >> 5) & 3);
    if (kind == 1)
    {
        float intensity = 0.15 + 0.15 * level;
        float dark = zaxLowerHalves(y - 0.5 * footprint, y + 0.5 * footprint);
        float low = pow(1.0 - intensity, 2.2);
        return min(c * mix(1.0 + 0.5 * intensity, low, dark), vec3(1.0));
    }
    if (kind == 2)
    {
        float strength = 0.5 + 0.25 * level;
        float lum = dot(c, vec3(0.2126, 0.7152, 0.0722));
        float width = mix(0.22, 0.5, sqrt(clamp(lum, 0.0, 1.0)));
        float d = (fract(y) - 0.5) / width;
        float beam = exp(-2.0 * d * d) / min(1.0, width * 1.2533);
        return min(c * mix(1.0, beam, strength), vec3(1.0));
    }
    return c;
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
    oColor = vec4(min(lit, vec3(1.0)), uAlpha * texelAlpha);
}
