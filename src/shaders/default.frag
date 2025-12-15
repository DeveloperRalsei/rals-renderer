#version 330 core

struct Material {
    vec4 color;

    vec3 ambient; // Comes from renderer
                  // which defined by user
    vec3 diffuse;
    vec3 specular;

    float shininess;
};

struct Texture {
    sampler2D diffuse0;
};

struct Light {
    int kind;
    vec3 position;

    vec3 ambient;
    vec3 diffuse;
    vec3 specular;

    vec4 objectColor;
};

struct Flags {
    bool useLighting;
};

in vec2 v_UV;
in vec3 v_normal;
in vec3 v_fragPos;

uniform int u_drawKind;
uniform vec3 viewPos;
uniform Material u_material;
uniform Texture u_texture;
uniform Light u_light;
uniform Flags u_flags;

out vec4 FragColor;

vec4 create_light_source(Light light);

void main() {
    // Ambient
    vec3 ambient = u_material.ambient * u_light.ambient;

    // Diffuse
    vec3 norm = normalize(v_normal);
    vec3 lightDir = normalize(u_light.position - v_fragPos);
    float diff = max(dot(norm, lightDir), 0.0);
    vec3 diffuse = (diff * u_material.diffuse) * u_light.diffuse;

    // Specular
    vec3 viewDir = normalize(viewPos - v_fragPos);
    vec3 reflectDir = reflect(-lightDir, norm);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );
    vec3 specular = (spec * u_material.specular) * u_light.specular;

    vec4 material = u_flags.useLighting 
        ? vec4(ambient + diffuse + specular, 1.0) 
        : vec4(1.0);

    switch (u_drawKind) {
        case 0: { // Basic
            FragColor = u_material.color * material;
            break;
        }
        case 1: { // Light
            // Light doesn't get affect by itself
            FragColor = u_light.objectColor;
            break;
        }
        case 2: { // Texture
            FragColor = texture(u_texture.diffuse0, v_UV) * material;
            break;
        }
        default: discard;
    };
}
