#version 330 core

#define MAX_LIGHT_COUNT 16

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

    float intensity;
    int falloff;

    float cutoff;
    float outer_cutoff;
};

struct Flags {
    bool useLighting;
};

in vec2 v_UV;
in vec3 v_normal;
in vec3 v_fragPos;

uniform int u_drawKind;
uniform vec3 u_viewPos;
uniform Material u_material;
uniform Texture u_texture;
uniform Light u_lights[MAX_LIGHT_COUNT];
uniform int u_light_object_color_idx;
uniform int u_lights_count;
uniform Flags u_flags;

out vec4 FragColor;

vec4 create_light_source(Light light);

void main() {
    if (u_drawKind > 2) discard;

    vec4 lightEffects = create_light_source(u_lights[0]);

    for (int i = 1; i < u_lights_count; i++) {
        lightEffects += create_light_source(u_lights[i]);
    }

    if (!u_flags.useLighting) lightEffects = vec4(1.0);

    FragColor = 
        // Basic
        u_drawKind == 0 ? u_material.color * lightEffects :
        // Texture
        u_drawKind == 1 ? texture(u_texture.diffuse, v_UV) * lightEffects :
        // Light Source
        u_drawKind == 2 ? vec4(u_lights[u_light_object_color_idx].objectColor, 1.0) : 
        // Unreachable
        vec4(1.0);
}

vec3 pointLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir);
vec3 directionalLight(Light light, vec3 normal, vec3 viewDir);
vec3 spotLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir);

vec4 create_light_source(Light light) {
    vec3 normal = normalize(v_normal);
    vec3 viewDir = normalize(u_viewPos - v_fragPos);
    vec3 fragPos = v_fragPos;

    vec3 result = 
        light.kind == 0 ? pointLight(light, normal, fragPos, viewDir) : 
        light.kind == 1 ? directionalLight(light, normal, viewDir) : 
        light.kind == 2 ? spotLight(light, normal, fragPos, viewDir) :
        vec3(1.0);

    return vec4(result, 1.0);
}

vec3 pointLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir) {
    float dist /* distance */ = length(light.position - fragPos);

    float linear = clamp(1.0 - dist / light.intensity, 0.0, 1.0);
    float q = 1.0 / (light.intensity * light.intensity);
    float quadratic = 1.0 / (1.0 + q * dist * dist);
    float hard = step(dist, light.intensity);

    float attenuation = 
        light.falloff == 0 ? 1.0 : // No effect
        light.falloff == 1 ? linear :
        light.falloff == 2 ? quadratic :
        hard;

    vec3 lightDir = normalize(light.position - fragPos);
    float diff = max(dot(normal, lightDir), 0.0);

    vec3 reflectDir = reflect(-lightDir, normal);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );

    vec3 ambient = u_material.ambient * light.ambient;
    vec3 diffuse = (diff * u_material.diffuse) * light.diffuse;
    vec3 specular = (spec * u_material.specular) * light.specular;

    if (u_drawKind == 2 && u_texture.useSpecular) specular *= vec3(texture(u_texture.specular, v_UV));

    ambient  *= attenuation;
    diffuse  *= attenuation;
    specular *= attenuation;

    return ambient + diffuse + specular;
}

vec3 directionalLight(Light light, vec3 normal, vec3 viewDir) {
    vec3 lightDir = normalize(-light.direction);
    float diff = max(dot(normal, lightDir), 0.0);

    vec3 reflectDir = reflect(-lightDir, normal);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );

    vec3 ambient = u_material.ambient * light.ambient;
    vec3 diffuse = (diff * u_material.diffuse) * light.diffuse;
    vec3 specular = (spec * u_material.specular) * light.specular;
    if (u_drawKind == 2 && u_texture.useSpecular) specular *= vec3(texture(u_texture.specular, v_UV));

    return ambient + diffuse + specular;
}

vec3 spotLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir) {
    vec3 lightDir = normalize(light.position - fragPos);
    float theta = dot(lightDir, normalize(-light.direction));
    float epsilon = light.cutoff - light.outer_cutoff;
    float intensity = clamp((theta - light.outer_cutoff) / epsilon, 0.0, 1.0);

    float diff = max(dot(normal, lightDir), 0.0);
    vec3 reflectDir = reflect(-lightDir, normal);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );

    vec3 ambient = u_material.ambient * light.ambient;
    vec3 diffuse = (diff * u_material.diffuse) * light.diffuse;
    vec3 specular = (spec * u_material.specular) * light.specular;

    diffuse *= intensity;
    specular *= intensity;

    if (u_drawKind == 2 && u_texture.useSpecular) specular *= vec3(texture(u_texture.specular, v_UV));

    return ambient + diffuse + specular;
}
