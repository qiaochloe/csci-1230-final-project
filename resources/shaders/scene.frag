#version 330 core

// Placeholder lighting for generated geometry, to be replaced by toon shading

in vec3 world_pos;
in vec3 world_norm;
in vec3 view_norm;
in vec3 color;
in float emissive;
in vec3 paint;
in float mask;

layout(location = 0) out vec4 frag_color;
layout(location = 1) out vec4 out_normal;

// Direction the sunlight travels
uniform vec3 sun_dir;
uniform vec3 sun_color;
uniform vec3 ambient_color;

void main() {
    vec3 normal = normalize(world_norm);
    float n_dot_l = max(dot(normal, -normalize(sun_dir)), 0.0);

    // Palette colors are picked in sRGB, so convert them to linear for lighting
    // A hard step on the mask keeps painted edges crisp. Its width follows
    // the screen space change of the mask so the edge is still antialiased.
    // https://iquilezles.org/articles/filterableprocedurals/
    float w = fwidth(mask);
    vec3 base = mix(color, paint, smoothstep(0.5 - w, 0.5 + w, mask));
    vec3 albedo = pow(base, vec3(2.2));

    vec3 lit = albedo * (ambient_color + sun_color * n_dot_l);
    // Emissive glows in the surface's own color, on top of the lighting
    lit += albedo * emissive;

    frag_color = vec4(lit, 1.0);
    out_normal = vec4(normalize(view_norm), 1.0);
}
