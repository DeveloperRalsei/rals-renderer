#version 330 core

layout (location = 0) in vec3 a_pos;
layout (location = 1) in vec2 a_normal;
layout (location = 2) in vec2 a_uv;

uniform mat4 model;
uniform mat4 view;
uniform mat4 proj;

out vec2 v_uv;

void main() {
    v_uv = a_uv;
    gl_Position = proj * view * model * vec4(a_pos, 1.0);
}
