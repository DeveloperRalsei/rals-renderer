#version 330 core

in vec2 v_tex_coord;

uniform sampler2D u_tex;

void main() {
    gl_FragColor = texture(u_tex, v_tex_coord);
}
