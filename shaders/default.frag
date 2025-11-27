#version 330 core

out vec4 FragColor;

in vec3 v_color;

uniform float u_color;

void main() {
    vec3 color_comb = v_color + u_color;
    FragColor = vec4(color_comb, 1.0);
}
