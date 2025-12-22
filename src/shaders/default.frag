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

    float intensity;
    int falloff;

    float cutoff;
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
uniform Light u_light;
uniform Flags u_flags;

out vec4 FragColor;

vec4 create_light_source(Light light);

void main() {
    vec4 lightEffects = create_light_source(u_light);

    if (u_drawKind > 2) discard;

    FragColor = 
        // Basic
        u_drawKind == 0 ? u_material.color * lightEffects :
        // Texture
        u_drawKind == 1 ? texture(u_texture.diffuse, v_UV) * lightEffects :
        // Light Source
        u_drawKind == 2 ? vec4(u_light.objectColor, 1.0) :
        // Unreachable
        vec4(1.0);
}

vec3 pointLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir);
vec3 directionalLight(Light light, vec3 normal, vec3 viewDir);
vec3 spotLight(Light light, vec3 normal, vec3 fragPos, vec3 viewDir);

vec4 create_light_source(Light light) {
    if (!u_flags.useLighting) return vec4(1.0);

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

    float linear = clamp(1.0 - dist / u_light.intensity, 0.0, 1.0);
    float q = 1.0 / (u_light.intensity * u_light.intensity);
    float quadratic = 1.0 / (1.0 + q * dist * dist);
    float hard = step(dist, u_light.intensity);

    float attenuation = 
        u_light.falloff == 0 ? 1.0 : // No effect
        u_light.falloff == 1 ? linear :
        u_light.falloff == 2 ? quadratic :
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

    float diff = max(dot(normal, lightDir), 0.0);
    vec3 reflectDir = reflect(-lightDir, normal);
    float spec = pow(
        max(dot(viewDir, reflectDir), 0.0),
        u_material.shininess
    );

    if (theta > light.cutoff) {
        vec3 ambient = u_material.ambient * light.ambient;
        vec3 diffuse = (diff * u_material.diffuse) * light.diffuse;
        vec3 specular = (spec * u_material.specular) * light.specular;
        if (u_drawKind == 2 && u_texture.useSpecular) specular *= vec3(texture(u_texture.specular, v_UV));

        return ambient + diffuse + specular;
    } else return u_material.ambient * light.ambient;
}
