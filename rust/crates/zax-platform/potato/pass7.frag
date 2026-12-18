#version 300 es

precision highp float;
precision highp int;

struct Push {
    vec4 DerezedPassSize;
    float SIZEH;
    float SIGMA_H;
    float FINE_GLOW;
    float m_glow;
    float m_glow_cutoff;
    float m_glow_low;
    float m_glow_high;
    float m_glow_dist;
    float m_glow_mask;
};
struct UBO {
    mat4x4 MVP;
};
float invsqrsigma = 0.0;

layout(std140) uniform Push_block_0Fragment { Push _group_0_binding_3_fs; };

vec2 vTexCoord_1 = vec2(0.0);

uniform highp sampler2D _group_0_binding_2_fs;

vec4 FragColor = vec4(0.0);

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

float gaussian_u0028_f1_u003b(inout float x) {
    float _e24 = x;
    float _e26 = x;
    float _e28 = invsqrsigma;
    return exp(((-(_e24) * _e26) * _e28));
}

vec3 plant_u0028_vf3_u003b_f1_u003b(inout vec3 tar, inout float r) {
    float t = 0.0;
    float _e27 = tar[0u];
    float _e29 = tar[1u];
    float _e32 = tar[2u];
    t = (max(max(_e27, _e29), _e32) + 1e-5);
    vec3 _e35 = tar;
    float _e36 = r;
    float _e38 = t;
    return ((_e35 * _e36) / vec3(_e38));
}

void main_1() {
    vec4 SourceSize1_ = vec4(0.0);
    float f = 0.0;
    vec2 tex = vec2(0.0);
    vec3 color = vec3(0.0);
    vec2 dx = vec2(0.0);
    float wsum = 0.0;
    float n = 0.0;
    vec3 pixel = vec3(0.0);
    vec3 param = vec3(0.0);
    float param_1 = 0.0;
    float w = 0.0;
    float param_2 = 0.0;
    float _e36 = _group_0_binding_3_fs.SIGMA_H;
    float _e39 = _group_0_binding_3_fs.SIGMA_H;
    invsqrsigma = (1.0 / ((2.0 * _e36) * _e39));
    vec4 _e43 = _group_0_binding_3_fs.DerezedPassSize;
    float _e45 = _group_0_binding_3_fs.FINE_GLOW;
    float _e47 = _group_0_binding_3_fs.FINE_GLOW;
    float _e49 = _group_0_binding_3_fs.FINE_GLOW;
    float _e52 = _group_0_binding_3_fs.FINE_GLOW;
    float _e56 = _group_0_binding_3_fs.FINE_GLOW;
    SourceSize1_ = (_e43 * mix(vec4(1.0, 1.0, 1.0, 1.0), vec4(_e45, _e47, (1.0 / _e49), (1.0 / _e52)), vec4(min((_e56 - 1.0), 1.0))));
    float _e63 = SourceSize1_[0u];
    float _e65 = vTexCoord_1[0u];
    f = fract((_e63 * _e65));
    float _e68 = f;
    f = (0.5 - _e68);
    vec4 _e70 = SourceSize1_;
    vec2 _e72 = vTexCoord_1;
    vec4 _e75 = SourceSize1_;
    vec4 _e78 = SourceSize1_;
    tex = ((floor((_e70.xy * _e72)) * _e75.zw) + (_e78.zw * 0.5));
    color = vec3(0.0, 0.0, 0.0);
    float _e83 = SourceSize1_[2u];
    dx = vec2(_e83, 0.0);
    wsum = 0.0;
    float _e86 = _group_0_binding_3_fs.SIZEH;
    n = -(_e86);
    bool loop_init = true;
    while(true) {
        if (!loop_init) {
            float _e133 = n;
            float _e135 = _group_0_binding_3_fs.SIZEH;
            if (!((_e133 <= _e135))) {
                break;
            }
        }
        loop_init = false;
        vec2 _e88 = tex;
        float _e89 = n;
        vec2 _e90 = dx;
        vec4 _e93 = texture(_group_0_binding_2_fs, vec2((_e88 + (_e90 * _e89))));
        pixel = _e93.xyz;
        float _e96 = _group_0_binding_3_fs.m_glow;
        if ((_e96 > 0.5)) {
            vec3 _e98 = pixel;
            float _e100 = _group_0_binding_3_fs.m_glow_cutoff;
            pixel = max((_e98 - vec3(_e100)), vec3(0.0));
            float _e106 = pixel[0u];
            float _e108 = pixel[1u];
            float _e111 = pixel[2u];
            float _e114 = _group_0_binding_3_fs.m_glow_cutoff;
            vec3 _e117 = pixel;
            param = _e117;
            param_1 = max((max(max(_e106, _e108), _e111) - _e114), 0.0);
            vec3 _e118 = plant_u0028_vf3_u003b_f1_u003b(param, param_1);
            pixel = _e118;
        }
        float _e119 = n;
        float _e120 = f;
        param_2 = (_e119 + _e120);
        float _e122 = gaussian_u0028_f1_u003b(param_2);
        w = _e122;
        vec3 _e123 = color;
        float _e124 = w;
        vec3 _e125 = pixel;
        color = (_e123 + (_e125 * _e124));
        float _e128 = wsum;
        float _e129 = w;
        wsum = (_e128 + _e129);
        float _e131 = n;
        n = (_e131 + 1.0);
        continue;
    }
    vec3 _e138 = color;
    float _e139 = wsum;
    color = (_e138 / vec3(_e139));
    vec3 _e142 = color;
    FragColor = vec4(_e142.x, _e142.y, _e142.z, 1.0);
    return;
}

void main() {
    vec2 vTexCoord = _vs2fs_location0;
    vTexCoord_1 = vTexCoord;
    main_1();
    vec4 _e3 = FragColor;
    _fs2p_location0 = _e3;
    return;
}

// Baked by tools/potato-bake (lot POTATO-GL): do not edit.
