#version 330 core

// Background for the scene pass. Space color plus a sun disc in the sky.
// The disc is decoration placed apart from the light direction.
// It is HDR, brighter than the bloom threshold, so it glows

in vec2 uv;

layout(location = 0) out vec4 frag_color;
layout(location = 1) out vec4 out_normal;

uniform mat4 inv_view_proj;
uniform vec3 camera_pos;
uniform vec3 sun_disc_dir;      // Normalized, world space
uniform vec3 background;
uniform vec3 sun_color;
uniform float sun_cos_radius;   // Cosine of the disc's angular radius
uniform bool show_sun;

void main() {
    // World space view ray through this pixel, from a point on the far plane
    vec4 far_point = inv_view_proj * vec4(uv * 2.0 - 1.0, 1.0, 1.0);
    vec3 dir = normalize(far_point.xyz / far_point.w - camera_pos);

    vec3 color = background;
    if (show_sun) {
        float c = dot(dir, sun_disc_dir);
        // One pixel of antialiasing on the rim
        float edge = max(fwidth(c), 1e-5);
        float disc = smoothstep(sun_cos_radius - edge, sun_cos_radius + edge, c);
        color = mix(color, sun_color, disc);
    }

    frag_color = vec4(color, 1.0);
    // No surface here
    out_normal = vec4(0.0);
}
