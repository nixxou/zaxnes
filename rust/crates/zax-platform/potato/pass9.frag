#version 300 es

precision highp float;
precision highp int;

struct Push {
    vec4 DerezedPassSize;
    float SIZEHB;
    float SIGMA_HB;
    float FINE_BLOOM;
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
    float _e23 = x;
    float _e25 = x;
    float _e27 = invsqrsigma;
    return exp(((-(_e23) * _e25) * _e27));
}

void main_1() {
    vec4 SourceSize1_ = vec4(0.0);
    float f = 0.0;
    vec2 tex = vec2(0.0);
    vec4 color = vec4(0.0);
    vec2 dx = vec2(0.0);
    float wsum = 0.0;
    float n = 0.0;
    vec4 pixel = vec4(0.0);
    float w = 0.0;
    float param = 0.0;
    float _e33 = _group_0_binding_3_fs.SIGMA_HB;
    float _e36 = _group_0_binding_3_fs.SIGMA_HB;
    invsqrsigma = (1.0 / ((2.0 * _e33) * _e36));
    vec4 _e40 = _group_0_binding_3_fs.DerezedPassSize;
    float _e42 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e44 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e46 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e49 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e53 = _group_0_binding_3_fs.FINE_BLOOM;
    SourceSize1_ = (_e40 * mix(vec4(1.0, 1.0, 1.0, 1.0), vec4(_e42, _e44, (1.0 / _e46), (1.0 / _e49)), vec4(min((_e53 - 1.0), 1.0))));
    float _e60 = SourceSize1_[0u];
    float _e62 = vTexCoord_1[0u];
    f = fract((_e60 * _e62));
    float _e65 = f;
    f = (0.5 - _e65);
    vec4 _e67 = SourceSize1_;
    vec2 _e69 = vTexCoord_1;
    vec4 _e72 = SourceSize1_;
    vec4 _e75 = SourceSize1_;
    tex = ((floor((_e67.xy * _e69)) * _e72.zw) + (_e75.zw * 0.5));
    color = vec4(0.0, 0.0, 0.0, 0.0);
    float _e80 = SourceSize1_[2u];
    dx = vec2(_e80, 0.0);
    wsum = 0.0;
    float _e83 = _group_0_binding_3_fs.SIZEHB;
    n = -(_e83);
    bool loop_init = true;
    while(true) {
        if (!loop_init) {
            float _e123 = n;
            float _e125 = _group_0_binding_3_fs.SIZEHB;
            if (!((_e123 <= _e125))) {
                break;
            }
        }
        loop_init = false;
        vec2 _e85 = tex;
        float _e86 = n;
        vec2 _e87 = dx;
        vec4 _e90 = texture(_group_0_binding_2_fs, vec2((_e85 + (_e87 * _e86))));
        pixel = _e90;
        float _e91 = n;
        float _e92 = f;
        param = (_e91 + _e92);
        float _e94 = gaussian_u0028_f1_u003b(param);
        w = _e94;
        float _e96 = pixel[0u];
        float _e98 = pixel[1u];
        float _e101 = pixel[2u];
        pixel[3u] = max(max(_e96, _e98), _e101);
        float _e105 = pixel[3u];
        float _e107 = pixel[3u];
        float _e110 = pixel[3u];
        pixel[3u] = (_e110 * (_e105 * _e107));
        vec4 _e113 = color;
        float _e114 = w;
        vec4 _e115 = pixel;
        color = (_e113 + (_e115 * _e114));
        float _e118 = wsum;
        float _e119 = w;
        wsum = (_e118 + _e119);
        float _e121 = n;
        n = (_e121 + 1.0);
        continue;
    }
    vec4 _e128 = color;
    float _e129 = wsum;
    color = (_e128 / vec4(_e129));
    vec4 _e132 = color;
    vec3 _e133 = _e132.xyz;
    float _e135 = color[3u];
    FragColor = vec4(_e133.x, _e133.y, _e133.z, pow(_e135, 0.333333));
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
