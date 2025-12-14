#version 330 core

struct Material {
    vec4 color;
};

struct Texture {
    sampler2D diffuse0;
};

struct Light {
    int kind;
    vec3 color;
    vec3 position;
};

in vec2 v_UV;
in vec3 v_normal;
in vec3 v_fragPos;

uniform int u_materialDrawKind;
uniform vec3 viewPos;
uniform Material u_material;
uniform Texture u_texture;
uniform Light u_light;

out vec4 FragColor;

vec4 create_light_source(Light light);

void main() {
    // Ambient
    float ambientStrength = 0.1;
    vec3 ambient = ambientStrength * u_light.color;

    // Diffuse
    vec3 norm = normalize(v_normal);
    vec3 lightDir = normalize(u_light.position - v_fragPos);
    float diff = max(dot(norm, lightDir), 0.0);
    vec3 diffuse = diff * u_light.color;

    // Specular
    float specularStrength = 0.5;
    vec3 viewDir = normalize(viewPos - v_fragPos);
    vec3 reflectDir = reflect(-lightDir, norm);
    float spec = pow(max(dot(viewDir, reflectDir) ,0.0), 64);
    vec3 specular = specularStrength * spec * u_light.color;

    vec4 lighting = vec4(ambient + diffuse + specular, 1.0);
    switch (u_materialDrawKind) {
        case 0: { // Basic
            FragColor = u_material.color * lighting;
            break;
        }
        case 1: { // Light
            // Light doesn't get affect by itself
            FragColor = vec4(u_light.color, 1.0);
            break;
        }
        case 2: { // Texture
            FragColor = texture(u_texture.diffuse0, v_UV) * lighting;
            break;
        }
        default: discard;
    };
}
