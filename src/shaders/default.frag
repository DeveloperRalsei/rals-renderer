#version 330 core

in vec2 v_uv;

uniform vec4 u_color;
uniform sampler2D u_tex;

void main() {
    gl_FragColor = texture(u_tex, v_uv) * u_color;
}
