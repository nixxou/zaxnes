#version 300 es

precision highp float;
precision highp int;

struct gen_gl_PerVertex {
    vec4 gen_gl_Position;
    float gen_gl_PointSize;
    float gen_gl_ClipDistance[1];
    float gen_gl_CullDistance[1];
};
struct UBO {
    mat4x4 MVP;
};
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
struct VertexOutput {
    vec4 gen_gl_Position;
    vec2 member;
};
gen_gl_PerVertex unnamed = gen_gl_PerVertex(vec4(0.0, 0.0, 0.0, 1.0), 1.0, float[1](0.0), float[1](0.0));

layout(std140) uniform UBO_block_0Vertex { UBO _group_0_binding_0_vs; };

vec4 Position_1 = vec4(0.0);

vec2 vTexCoord = vec2(0.0);

vec2 TexCoord_1 = vec2(0.0);

layout(location = 0) in vec4 _p2vs_location0;
layout(location = 1) in vec2 _p2vs_location1;
smooth out vec2 _vs2fs_location0;

void main_1() {
    mat4x4 _e9 = _group_0_binding_0_vs.MVP;
    vec4 _e10 = Position_1;
    unnamed.gen_gl_Position = (_e9 * _e10);
    vec2 _e13 = TexCoord_1;
    vTexCoord = _e13;
    return;
}

void main() {
    vec4 Position = _p2vs_location0;
    vec2 TexCoord = _p2vs_location1;
    Position_1 = Position;
    TexCoord_1 = TexCoord;
    main_1();
    float _e8 = unnamed.gen_gl_Position.y;
    unnamed.gen_gl_Position.y = -(_e8);
    vec4 _e10 = unnamed.gen_gl_Position;
    vec2 _e11 = vTexCoord;
    VertexOutput _tmp_return = VertexOutput(_e10, _e11);
    gl_Position = _tmp_return.gen_gl_Position;
    _vs2fs_location0 = _tmp_return.member;
    gl_Position.yz = vec2(-gl_Position.y, gl_Position.z * 2.0 - gl_Position.w);
    return;
}

// Baked by tools/potato-bake (lot POTATO-GL): do not edit.
