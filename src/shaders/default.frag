#version 330 core

out vec4 FragColor;

in vec3 v_color;

uniform vec3 u_color;

void main() {
    vec3 color_comb = v_color.rgb + u_color.rgb;
    FragColor = vec4(color_comb, 1.0);
}
