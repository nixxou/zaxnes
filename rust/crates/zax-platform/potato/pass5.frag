#version 300 es

precision highp float;
precision highp int;

struct Push {
    uint FrameCount;
    vec4 SourceSize;
    float lsmooth;
};
struct UBO {
    mat4x4 MVP;
};
layout(std140) uniform Push_block_0Fragment { Push _group_0_binding_4_fs; };

uniform highp sampler2D _group_0_binding_2_fs;

uniform highp sampler2D _group_0_binding_3_fs;

vec2 vTexCoord_1 = vec2(0.0);

vec4 FragColor = vec4(0.0);

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

float dist_u0028_vf3_u003b_vf3_u003b(inout vec3 A, inout vec3 B) {
    float r = 0.0;
    vec3 d = vec3(0.0);
    vec3 c = vec3(0.0);
    float _e33 = A[0u];
    float _e35 = B[0u];
    r = (0.5 * (_e33 + _e35));
    vec3 _e38 = A;
    vec3 _e39 = B;
    d = (_e38 - _e39);
    float _e41 = r;
    float _e43 = r;
    c = vec3((2.0 + _e41), 4.0, (3.0 - _e43));
    vec3 _e46 = c;
    vec3 _e47 = d;
    vec3 _e49 = d;
    return (sqrt(dot((_e46 * _e47), _e49)) / 3.0);
}

void main_1() {
    float m = 0.0;
    vec2 dx = vec2(0.0);
    vec2 dy = vec2(0.0);
    vec2 y2_ = vec2(0.0);
    vec2 x2_ = vec2(0.0);
    float ltotal = 0.0;
    float lhistory = 0.0;
    vec3 l1_ = vec3(0.0);
    vec3 r1_ = vec3(0.0);
    vec3 l2_ = vec3(0.0);
    vec3 r2_ = vec3(0.0);
    float c1_ = 0.0;
    vec3 param = vec3(0.0);
    vec3 param_1 = vec3(0.0);
    float c2_ = 0.0;
    vec3 param_2 = vec3(0.0);
    vec3 param_3 = vec3(0.0);
    float c3_ = 0.0;
    vec3 param_4 = vec3(0.0);
    vec3 param_5 = vec3(0.0);
    float _e49 = _group_0_binding_4_fs.SourceSize[0u];
    float _e53 = _group_0_binding_4_fs.SourceSize[1u];
    m = max(log2(_e49), log2(_e53));
    float _e56 = m;
    m = (floor(max(_e56, 1.0)) - 1.0);
    float _e62 = _group_0_binding_4_fs.SourceSize[0u];
    dx = vec2((1.0 / _e62), 0.0);
    float _e67 = _group_0_binding_4_fs.SourceSize[1u];
    dy = vec2(0.0, (1.0 / _e67));
    vec2 _e70 = dy;
    y2_ = (_e70 * 2.0);
    vec2 _e72 = dx;
    x2_ = (_e72 * 2.0);
    ltotal = 0.0;
    float _e74 = m;
    vec4 _e75 = textureLod(_group_0_binding_2_fs, vec2(vec2(0.3, 0.3)), _e74);
    float _e78 = ltotal;
    ltotal = (_e78 + length(_e75.xyz));
    float _e80 = m;
    vec4 _e81 = textureLod(_group_0_binding_2_fs, vec2(vec2(0.3, 0.7)), _e80);
    float _e84 = ltotal;
    ltotal = (_e84 + length(_e81.xyz));
    float _e86 = m;
    vec4 _e87 = textureLod(_group_0_binding_2_fs, vec2(vec2(0.7, 0.3)), _e86);
    float _e90 = ltotal;
    ltotal = (_e90 + length(_e87.xyz));
    float _e92 = m;
    vec4 _e93 = textureLod(_group_0_binding_2_fs, vec2(vec2(0.7, 0.7)), _e92);
    float _e96 = ltotal;
    ltotal = (_e96 + length(_e93.xyz));
    float _e98 = ltotal;
    ltotal = (_e98 * 0.25);
    float _e100 = ltotal;
    ltotal = pow((0.57735026 * _e100), 0.7);
    vec4 _e103 = texture(_group_0_binding_3_fs, vec2(vec2(0.5, 0.5)));
    lhistory = _e103.w;
    float _e105 = ltotal;
    float _e106 = lhistory;
    ltotal = mix(_e105, _e106, 0.7);
    vec2 _e108 = vTexCoord_1;
    vec4 _e109 = texture(_group_0_binding_2_fs, vec2(_e108));
    l1_ = _e109.xyz;
    vec2 _e111 = vTexCoord_1;
    vec2 _e112 = dx;
    vec4 _e114 = texture(_group_0_binding_2_fs, vec2((_e111 + _e112)));
    r1_ = _e114.xyz;
    vec2 _e116 = vTexCoord_1;
    vec2 _e117 = dx;
    vec4 _e119 = texture(_group_0_binding_2_fs, vec2((_e116 - _e117)));
    l2_ = _e119.xyz;
    vec2 _e121 = vTexCoord_1;
    vec2 _e122 = x2_;
    vec4 _e124 = texture(_group_0_binding_2_fs, vec2((_e121 + _e122)));
    r2_ = _e124.xyz;
    vec3 _e126 = l2_;
    param = _e126;
    vec3 _e127 = l1_;
    param_1 = _e127;
    float _e128 = dist_u0028_vf3_u003b_vf3_u003b(param, param_1);
    c1_ = _e128;
    vec3 _e129 = l1_;
    param_2 = _e129;
    vec3 _e130 = r1_;
    param_3 = _e130;
    float _e131 = dist_u0028_vf3_u003b_vf3_u003b(param_2, param_3);
    c2_ = _e131;
    vec3 _e132 = r2_;
    param_4 = _e132;
    vec3 _e133 = r1_;
    param_5 = _e133;
    float _e134 = dist_u0028_vf3_u003b_vf3_u003b(param_4, param_5);
    c3_ = _e134;
    float _e135 = c1_;
    float _e136 = c2_;
    float _e137 = c3_;
    float _e138 = ltotal;
    FragColor = vec4(_e135, _e136, _e137, _e138);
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
