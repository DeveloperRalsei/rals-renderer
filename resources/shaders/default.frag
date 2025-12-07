#version 330 core

struct Material {
    vec4 color;
    sampler2D texNormal;
};

struct Flags {
    bool useTex;
};

in vec2 v_UV;

uniform Material u_material;
uniform Flags u_flags;

out vec4 FragColor;

void main() {
    vec4 baseColor = u_material.color;

    if (u_flags.useTex) {
        baseColor *= texture(u_material.texNormal, v_UV);
    }

    FragColor = baseColor;
}
