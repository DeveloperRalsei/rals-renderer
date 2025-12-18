#version 330 core

struct Material {
    // Basic material color
    vec4 color;

    // Comes from renderer   
    // which defined by user
    vec3 ambient; 
    vec3 diffuse;
    vec3 specular;

    float shininess;
};

struct Texture {
    sampler2D diffuse;
    sampler2D specular;

    bool useSpecular;
};

struct Light {
    int kind;

    vec3 position;
    vec3 direction;

    vec3 ambient;
    vec3 diffuse;
    vec3 specular;

    vec3 objectColor;

    float constant;
    float linear;
    float quadratic;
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
    vec4 lightEffects = create_light_source(u_light);

    switch (u_drawKind) {
        case 0: { // Basic
            FragColor = u_material.color * lightEffects;
            break;
        }
        case 1: { // Texture
            FragColor = texture(u_texture.diffuse, v_UV) * lightEffects;
            break;
        }
        case 2: { // Light
            // Light doesn't get affect by itself
            FragColor = vec4(u_light.objectColor, 1.0);
            break;
        }
        default: discard;
    };
}

vec4 pointLight(Light light);
vec4 directionalLight(Light light);
vec4 spotLight(Light light);

vec4 create_light_source(Light light) {
    if (!u_flags.useLighting) return vec4(1.0);

    vec4 result;

    switch (light.kind) {
        case 0: 
            result = pointLight(light);
            break;
        case 1: 
            result = directionalLight(light);
            break;
        case 2: 
            result = spotLight(light);
            break;
        default:
            // Unreachable
            result = vec4(1.0);
    }

    return result;
}

vec4 pointLight(Light light) {
    float distance = length(light.position - v_fragPos);
    float attenuation = 1.0 / (light.constant + light.linear * distance +
                       light.quadratic * (distance * distance));

    // Ambient
    vec4 ambient = vec4(u_material.ambient * light.ambient, 1.0);
    // ambient *= attenation;

    // normal
    vec3 norm = normalize(v_normal);

    // Diffuse
    vec3 lightDir = normalize(light.position - v_fragPos);
    float diff = max(dot(norm, lightDir), 0.0);
    vec4 diffuse = vec4((diff * u_material.diffuse) * light.diffuse, 1.0);
    // diffuse *= attenation;

    // Specular
    vec3 viewDir = normalize(viewPos - v_fragPos);
    vec3 reflectDir = reflect(-lightDir, norm);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );
    vec4 specular = vec4((spec * u_material.specular) * light.specular, 1.0);
    // specular *= attenation;
    if (u_drawKind == 2 && u_texture.useSpecular) specular *= texture(u_texture.specular, v_UV);

    return ambient + diffuse + specular;
}

vec4 directionalLight(Light light) {
    // Ambient
    vec4 ambient = vec4(u_material.ambient * light.ambient, 1.0);

    // normal
    vec3 norm = normalize(v_normal);

    // Diffuse
    vec3 lightDir = normalize(-light.direction);
    float diff = max(dot(norm, lightDir), 0.0);
    vec4 diffuse = vec4((diff * u_material.diffuse) * light.diffuse, 1.0);

    // Specular
    vec3 viewDir = normalize(viewPos - v_fragPos);
    vec3 reflectDir = reflect(-lightDir, norm);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );
    vec4 specular = vec4((spec * u_material.specular) * light.specular, 1.0);
    if (u_drawKind == 2 && u_texture.useSpecular) specular *= texture(u_texture.specular, v_UV);

    return ambient + diffuse + specular;
}

vec4 spotLight(Light light) {
    return vec4(1.0);
}
