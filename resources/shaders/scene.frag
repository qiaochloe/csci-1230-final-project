#version 330 core

// Placeholder lighting for generated geometry, to be replaced by toon shading

in vec3 world_pos;
in vec3 world_norm;
in vec3 view_norm;
in vec3 color;
in float emissive;

layout(location = 0) out vec4 frag_color;
layout(location = 1) out vec4 out_normal;

// Direction the sunlight travels
uniform vec3 sun_dir;
uniform vec3 sun_color;
uniform vec3 ambient_color;

void main() {
    vec3 normal = normalize(world_norm);
    float n_dot_l = max(dot(normal, -normalize(sun_dir)), 0.0);

    vec3 lit = color * (ambient_color + sun_color * n_dot_l);
    // Emissive glows in the surface's own color, on top of the lighting
    lit += color * emissive;

    frag_color = vec4(lit, 1.0);
    out_normal = vec4(normalize(view_norm), 1.0);
}
