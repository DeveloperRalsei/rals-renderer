#version 330 core

layout (location = 0) in vec3 a_pos;
layout (location = 1) in vec3 a_normal;
layout (location = 2) in vec2 a_UV;

uniform mat4 model;
uniform mat4 view;
uniform mat4 proj;

out vec2 v_UV;
out vec3 v_normal;
out vec3 v_fragPos;

void main() {
    v_UV = a_UV;
    v_normal = mat3(transpose(inverse(model))) * a_normal;
    v_fragPos = vec3(model * vec4(a_pos, 1.0));

    gl_Position = proj * view * model * vec4(a_pos, 1.0);
}
