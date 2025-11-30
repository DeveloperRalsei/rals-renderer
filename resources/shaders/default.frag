#version 330 core

in vec2 v_tex_coord;
in vec3 v_ver_color;

uniform sampler2D u_tex_1;
uniform sampler2D u_tex_2;

void main() {
    gl_FragColor = mix(
        texture(u_tex_1, v_tex_coord),
        texture(u_tex_2, v_tex_coord), 
        0.4
    );
}
