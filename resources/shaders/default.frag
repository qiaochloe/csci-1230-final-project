#version 330 core

// World-space position and normal received from the vertex shader
in vec3 world_pos;
in vec3 world_norm;
in vec3 view_norm;

// Output color and view-space normal
layout(location = 0) out vec4 frag_color;
layout(location = 1) out vec4 out_normal;

// MAX_LIGHTS, and the light type constants
#define MAX_LIGHTS 8
#define LIGHT_DIRECTIONAL 0
#define LIGHT_POINT 1
#define LIGHT_SPOT 2

// Global coefficients
uniform float ka;
uniform float kd;
uniform float ks;

// Material of the object being drawn
uniform vec4 c_ambient;
uniform vec4 c_diffuse;
uniform vec4 c_specular;
uniform vec4 c_emissive;
uniform float shininess;

// Lights in the scene, one slot per array per light
uniform vec4 light_pos[MAX_LIGHTS];       // Point and spot lights
uniform vec4 light_dir[MAX_LIGHTS];       // Directional and spot lights
uniform vec4 light_color[MAX_LIGHTS];
uniform vec3 light_function[MAX_LIGHTS];  // Attenuation function
uniform float light_angle[MAX_LIGHTS];    // Spot lights only, in RADIANS
uniform float light_penumbra[MAX_LIGHTS]; // Spot lights only, in RADIANS
uniform int light_type[MAX_LIGHTS];
uniform int num_lights;

uniform vec3 camera_pos;

// How much of a light reaches a point, and from which direction
struct LightSample {
    // Unit vector from the point toward the light
    vec3 point_to_light;
    // Attenuation from distance, and from angle for a spot light
    vec4 f_att;
};

// The direction and attenuation from a point to the light at index i,
// shared by point and spot lights
LightSample positional(int i, vec3 point_pos) {
    vec3 light_point = light_pos[i].xyz;
    vec3 point_to_light = normalize(light_point - point_pos);

    float c1 = light_function[i][0];
    float c2 = light_function[i][1];
    float c3 = light_function[i][2];
    float light_distance = distance(point_pos, light_point);
    float att = min(
        1.0,
        1.0 / (c1 + light_distance * c2 + light_distance * light_distance * c3)
    );
    vec4 f_att = vec4(att, att, att, 1.0);

    return LightSample(point_to_light, f_att);
}

// How the light at index i illuminates point_pos, accounting for distance
// attenuation and spotlight falloff
LightSample sample_at(int i, vec3 point_pos) {
    if (light_type[i] == LIGHT_POINT) {
        return positional(i, point_pos);
    }

    if (light_type[i] == LIGHT_SPOT) {
        LightSample sampled = positional(i, point_pos);

        // Spot lights also fall off based on the angle from the light's
        // direction
        float angle = light_angle[i];
        float theta = acos(
            clamp(dot(-sampled.point_to_light, normalize(light_dir[i].xyz)), -1.0, 1.0)
        );
        float inner_angle = max(angle - light_penumbra[i], 0.0);
        if (theta >= angle) {
            sampled.f_att = vec4(0.0);
        } else if (theta > inner_angle) {
            float x = (theta - inner_angle) / (angle - inner_angle);
            float falloff = 1.0 - (-2.0 * x * x * x + 3.0 * x * x);
            sampled.f_att *= falloff;
        }

        return sampled;
    }

    // LIGHT_DIRECTIONAL
    return LightSample(-normalize(light_dir[i].xyz), vec4(1.0));
}

// What the light at index i adds at a surface point
vec4 phong(int i, vec3 point_pos, vec3 normal, vec3 view_dir) {
    LightSample sampled = sample_at(i, point_pos);
    vec3 point_to_light = sampled.point_to_light;
    vec4 f_att = sampled.f_att;

    // Compute the diffuse term
    float diffuse_refl = max(dot(normal, point_to_light), 0.0);
    vec4 diffuse_term = kd * c_diffuse * diffuse_refl;

    // Compute the specular term
    float specular_refl = max(dot(reflect(-point_to_light, normal), view_dir), 0.0);
    vec4 specular_term = shininess > 0.0
        ? ks * c_specular * pow(specular_refl, shininess)
        : vec4(0.0);

    return f_att * light_color[i] * (diffuse_term + specular_term);
}

// Calculates the RGBA of a fragment
void main() {
    vec3 normal = normalize(world_norm);
    vec3 view_dir = normalize(camera_pos - world_pos);

    // Add the ambient term
    vec4 illum = vec4(0.0, 0.0, 0.0, 1.0);
    illum += vec4((ka * c_ambient).rgb, 0.0);

    // Add the diffuse and specular terms, one light at a time
    for (int i = 0; i < num_lights; i++) {
        illum += phong(i, world_pos, normal, view_dir);
    }

    // Emissive surfaces glow regardless of lighting
    illum += vec4(c_emissive.rgb, 0.0);

    // Light and material alpha add up above, so reset it
    frag_color = vec4(illum.rgb, 1.0);
    out_normal = vec4(normalize(view_norm), 1.0);
}
