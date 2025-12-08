#version 330 core

struct Material {
    vec4 color;
};

struct Texture {
    sampler2D diffuse0;
};

struct Flags {
    bool useTex;
};

in vec2 v_UV;

uniform Material u_material;
uniform Flags u_flags;
uniform Texture u_texture;

out vec4 FragColor;

void main() {
    // vec4 baseColor = u_material.color;
    //
    // if (u_flags.useTex) {
    //     baseColor *= texture(u_material.tex0, v_UV);
    // }
    //
    // FragColor = baseColor;

    if (u_flags.useTex) FragColor = texture(u_texture.diffuse0, v_UV);
    else FragColor = u_material.color;
}
