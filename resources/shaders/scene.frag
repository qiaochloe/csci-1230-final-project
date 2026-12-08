#version 330 core

// Toon shading for generated geometry.
//
// Sunlight and shadow go through the same ramp, so shadows become one more
// flat band. The darkest band takes the seed's shade color instead of going
// black, then a neon rim light and the emissive glow go on top

in vec3 world_pos;
in vec3 world_norm;
in vec3 view_norm;
in vec3 color;
in float emissive;
in vec3 paint;
in float mask;
in vec4 light_space_pos;

layout(location = 0) out vec4 frag_color;
layout(location = 1) out vec4 out_normal;

uniform vec3 camera_pos;

// Sun
uniform vec3 sun_dir;           // Direction the sunlight travels, normalized
uniform vec3 sun_color;
uniform vec3 shade_color;       // Color of the shadow band, never black. Linear

// Toon
uniform int toon_bands;         // Lit bands above the shadow band. 0 is smooth
uniform float toon_threshold;   // N dot L where the shadow band ends
uniform vec3 rim_color;
uniform float rim_power;
uniform float rim_strength;
uniform float emissive_strength;

// Shadows
uniform sampler2D shadow_map;
uniform bool shadows_enabled;
uniform int pcf_radius;         // 0 is hard, 1 filters 3 by 3, 2 is 5 by 5
uniform float shadow_bias_min;
uniform float shadow_bias_slope;

// How lit this fragment is by the sun, from 0 in shadow to 1 fully lit.
// Averages a (2r + 1) by (2r + 1) block of depth comparisons.
// `ng` is the faceted surface normal. A face turned away from the sun is in
// shadow by definition, and comparing it against its own depth in the map
// is what causes acne along the terminator
float shadow_factor(vec3 n, vec3 ng, vec3 l) {
    if (!shadows_enabled) {
        return 1.0;
    }
    if (dot(ng, l) <= 0.0) {
        return 0.0;
    }

    vec3 p = light_space_pos.xyz / light_space_pos.w * 0.5 + 0.5;
    // Beyond the light's far plane
    if (p.z > 1.0) {
        return 1.0;
    }

    // Surfaces at grazing angles to the sun need more bias
    float bias = max(shadow_bias_slope * (1.0 - dot(n, l)), shadow_bias_min);
    vec2 texel = 1.0 / vec2(textureSize(shadow_map, 0));
    int r = max(pcf_radius, 0);
    float lit = 0.0;
    for (int x = -r; x <= r; x++) {
        for (int y = -r; y <= r; y++) {
            float closest = texture(shadow_map, p.xy + vec2(x, y) * texel).r;
            lit += p.z - bias > closest ? 0.0 : 1.0;
        }
    }
    float taps = float((2 * r + 1) * (2 * r + 1));
    return lit / taps;
}

// Turns N dot L into flat bands. Below the threshold is the shadow band at
// 0, and the rest splits evenly into `toon_bands` steps up to 1. Each step
// edge is antialiased over one pixel. 0 bands turns banding off
float toon_ramp(float x) {
    if (toon_bands == 0) {
        return clamp(x, 0.0, 1.0);
    }
    float bands = float(max(toon_bands, 1));
    float t = (clamp(x, 0.0, 1.0) - toon_threshold) / max(1.0 - toon_threshold, 1e-4);
    float scaled = t * bands + 1.0;
    float w = max(fwidth(scaled), 1e-4);
    float band = floor(scaled) + smoothstep(1.0 - w, 1.0, fract(scaled));
    return clamp(band, 0.0, bands) / bands;
}

void main() {
    vec3 n = normalize(world_norm);
    vec3 l = normalize(-sun_dir);
    vec3 v = normalize(camera_pos - world_pos);

    // Faceted normal from screen space derivatives, before any branching.
    // Only front faces are drawn, so flip it to face the camera
    vec3 ng = normalize(cross(dFdx(world_pos), dFdy(world_pos)));
    if (dot(ng, v) < 0.0) {
        ng = -ng;
    }

    // A hard step on the mask keeps painted edges crisp. Its width follows
    // the screen space change of the mask so the edge is still antialiased.
    // https://iquilezles.org/articles/filterableprocedurals/
    float w = fwidth(mask);
    vec3 base = mix(color, paint, smoothstep(0.5 - w, 0.5 + w, mask));
    // Palette colors are picked in sRGB, so convert them to linear for lighting
    vec3 albedo = pow(base, vec3(2.2));

    float n_dot_l = max(dot(n, l), 0.0);
    float toon = toon_ramp(n_dot_l * shadow_factor(n, ng, l));
    vec3 lit = albedo * mix(shade_color, sun_color, toon);

    // Rim light, a hard-edged fresnel term that is stronger on the lit side
    float rim_raw = pow(1.0 - max(dot(n, v), 0.0), rim_power);
    float rim_w = max(fwidth(rim_raw), 1e-4);
    float rim = smoothstep(0.5 - rim_w, 0.5 + rim_w, rim_raw);
    lit += rim_color * rim * rim_strength * (0.35 + 0.65 * toon);

    // Emissive glows in the surface's own color, on top of the lighting
    lit += albedo * emissive * emissive_strength;

    frag_color = vec4(lit, 1.0);
    out_normal = vec4(normalize(view_norm), 1.0);
}
