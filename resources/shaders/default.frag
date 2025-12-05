#version 330 core

in vec2 v_tex_coord;

uniform sampler2D u_tex;
uniform vec4 u_color;

void main() {
    gl_FragColor = u_color;
}
