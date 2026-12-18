#version 300 es

precision highp float;
precision highp int;

struct Push {
    vec4 SourceSize;
    vec4 DerezedPassSize;
    float SIZEV;
    float SIGMA_V;
    float FINE_GLOW;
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
    vec3 color = vec3(0.0);
    vec2 dy = vec2(0.0);
    float wsum = 0.0;
    float n = 0.0;
    vec3 pixel = vec3(0.0);
    float w = 0.0;
    float param = 0.0;
    float _e33 = _group_0_binding_3_fs.SIGMA_V;
    float _e36 = _group_0_binding_3_fs.SIGMA_V;
    invsqrsigma = (1.0 / ((2.0 * _e33) * _e36));
    float _e41 = _group_0_binding_3_fs.SourceSize[0u];
    float _e44 = _group_0_binding_3_fs.DerezedPassSize[1u];
    float _e47 = _group_0_binding_3_fs.SourceSize[2u];
    float _e50 = _group_0_binding_3_fs.DerezedPassSize[3u];
    float _e53 = _group_0_binding_3_fs.FINE_GLOW;
    float _e55 = _group_0_binding_3_fs.FINE_GLOW;
    float _e57 = _group_0_binding_3_fs.FINE_GLOW;
    float _e60 = _group_0_binding_3_fs.FINE_GLOW;
    float _e64 = _group_0_binding_3_fs.FINE_GLOW;
    SourceSize1_ = (vec4(_e41, _e44, _e47, _e50) * mix(vec4(1.0, 1.0, 1.0, 1.0), vec4(_e53, _e55, (1.0 / _e57), (1.0 / _e60)), vec4(min((_e64 - 1.0), 1.0))));
    float _e71 = SourceSize1_[1u];
    float _e73 = vTexCoord_1[1u];
    f = fract((_e71 * _e73));
    float _e76 = f;
    f = (0.5 - _e76);
    vec4 _e78 = SourceSize1_;
    vec2 _e80 = vTexCoord_1;
    vec4 _e83 = SourceSize1_;
    vec4 _e86 = SourceSize1_;
    tex = ((floor((_e78.xy * _e80)) * _e83.zw) + (_e86.zw * 0.5));
    color = vec3(0.0, 0.0, 0.0);
    float _e91 = SourceSize1_[3u];
    dy = vec2(0.0, _e91);
    wsum = 0.0;
    float _e94 = _group_0_binding_3_fs.SIZEV;
    n = -(_e94);
    bool loop_init = true;
    while(true) {
        if (!loop_init) {
            float _e117 = n;
            float _e119 = _group_0_binding_3_fs.SIZEV;
            if (!((_e117 <= _e119))) {
                break;
            }
        }
        loop_init = false;
        vec2 _e96 = tex;
        float _e97 = n;
        vec2 _e98 = dy;
        vec4 _e101 = texture(_group_0_binding_2_fs, vec2((_e96 + (_e98 * _e97))));
        pixel = _e101.xyz;
        float _e103 = n;
        float _e104 = f;
        param = (_e103 + _e104);
        float _e106 = gaussian_u0028_f1_u003b(param);
        w = _e106;
        vec3 _e107 = color;
        float _e108 = w;
        vec3 _e109 = pixel;
        color = (_e107 + (_e109 * _e108));
        float _e112 = wsum;
        float _e113 = w;
        wsum = (_e112 + _e113);
        float _e115 = n;
        n = (_e115 + 1.0);
        continue;
    }
    vec3 _e122 = color;
    float _e123 = wsum;
    color = (_e122 / vec3(_e123));
    vec3 _e126 = color;
    FragColor = vec4(_e126.x, _e126.y, _e126.z, 1.0);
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
