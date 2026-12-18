#version 300 es

precision highp float;
precision highp int;

struct Push {
    vec4 SourceSize;
    vec4 DerezedPassSize;
    float SIZEVB;
    float SIGMA_VB;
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
    float _e22 = x;
    float _e24 = x;
    float _e26 = invsqrsigma;
    return exp(((-(_e22) * _e24) * _e26));
}

void main_1() {
    vec4 SourceSize1_ = vec4(0.0);
    float f = 0.0;
    vec2 tex = vec2(0.0);
    vec4 color = vec4(0.0);
    vec2 dy = vec2(0.0);
    float wsum = 0.0;
    float n = 0.0;
    vec4 pixel = vec4(0.0);
    float w = 0.0;
    float param = 0.0;
    float _e32 = _group_0_binding_3_fs.SIGMA_VB;
    float _e35 = _group_0_binding_3_fs.SIGMA_VB;
    invsqrsigma = (1.0 / ((2.0 * _e32) * _e35));
    vec4 _e39 = _group_0_binding_3_fs.SourceSize;
    SourceSize1_ = _e39;
    vec4 _e41 = _group_0_binding_3_fs.DerezedPassSize;
    vec2 _e42 = _e41.yw;
    SourceSize1_[1u] = _e42.x;
    SourceSize1_[3u] = _e42.y;
    vec4 _e47 = SourceSize1_;
    float _e49 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e51 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e53 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e56 = _group_0_binding_3_fs.FINE_BLOOM;
    float _e60 = _group_0_binding_3_fs.FINE_BLOOM;
    SourceSize1_ = (_e47 * mix(vec4(1.0, 1.0, 1.0, 1.0), vec4(_e49, _e51, (1.0 / _e53), (1.0 / _e56)), vec4(min((_e60 - 1.0), 1.0))));
    float _e67 = SourceSize1_[1u];
    float _e69 = vTexCoord_1[1u];
    f = fract((_e67 * _e69));
    float _e72 = f;
    f = (0.5 - _e72);
    vec4 _e74 = SourceSize1_;
    vec2 _e76 = vTexCoord_1;
    vec4 _e79 = SourceSize1_;
    vec4 _e82 = SourceSize1_;
    tex = ((floor((_e74.xy * _e76)) * _e79.zw) + (_e82.zw * 0.5));
    color = vec4(0.0, 0.0, 0.0, 0.0);
    float _e87 = SourceSize1_[3u];
    dy = vec2(0.0, _e87);
    wsum = 0.0;
    float _e90 = _group_0_binding_3_fs.SIZEVB;
    n = -(_e90);
    bool loop_init = true;
    while(true) {
        if (!loop_init) {
            float _e121 = n;
            float _e123 = _group_0_binding_3_fs.SIZEVB;
            if (!((_e121 <= _e123))) {
                break;
            }
        }
        loop_init = false;
        vec2 _e92 = tex;
        float _e93 = n;
        vec2 _e94 = dy;
        vec4 _e97 = texture(_group_0_binding_2_fs, vec2((_e92 + (_e94 * _e93))));
        pixel = _e97;
        float _e98 = n;
        float _e99 = f;
        param = (_e98 + _e99);
        float _e101 = gaussian_u0028_f1_u003b(param);
        w = _e101;
        float _e103 = pixel[3u];
        float _e105 = pixel[3u];
        float _e108 = pixel[3u];
        pixel[3u] = (_e108 * (_e103 * _e105));
        vec4 _e111 = color;
        float _e112 = w;
        vec4 _e113 = pixel;
        color = (_e111 + (_e113 * _e112));
        float _e116 = wsum;
        float _e117 = w;
        wsum = (_e116 + _e117);
        float _e119 = n;
        n = (_e119 + 1.0);
        continue;
    }
    vec4 _e126 = color;
    float _e127 = wsum;
    color = (_e126 / vec4(_e127));
    vec4 _e130 = color;
    vec3 _e131 = _e130.xyz;
    float _e133 = color[3u];
    FragColor = vec4(_e131.x, _e131.y, _e131.z, pow(_e133, 0.175));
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
