#version 300 es

precision highp float;
precision highp int;

struct UBO {
    mat4x4 MVP;
};
vec4 FragColor = vec4(0.0);

uniform highp sampler2D _group_0_binding_2_fs;

vec2 vTexCoord_1 = vec2(0.0);

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

void main_1() {
    vec2 _e6 = vTexCoord_1;
    vec4 _e7 = texture(_group_0_binding_2_fs, vec2(_e6));
    vec3 _e8 = _e7.xyz;
    FragColor = vec4(_e8.x, _e8.y, _e8.z, 1.0);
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
