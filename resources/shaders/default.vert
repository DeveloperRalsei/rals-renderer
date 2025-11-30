#version 330 core

layout (location = 0) in vec2 a_pos;
layout (location = 1) in vec3 a_ver_color;
layout (location = 2) in vec2 a_tex_coord;

out vec2 v_tex_coord;
out vec3 v_ver_color;

uniform mat4 trans;

void main() {
    v_tex_coord = a_tex_coord;
    v_ver_color = a_ver_color;
    gl_Position = trans * vec4(a_pos, 0.0, 1.0);
}
