#version 330 core

in vec2 uv;
out vec4 frag_color;

uniform sampler2D prev;

// Lift raises the shadows
// Gain scales the highlights 
// Gamma bends the midtones
uniform vec3 lift;
uniform vec3 gamma;
uniform vec3 gain;
uniform float saturation;
uniform float contrast;

void main() {
    vec4 color = texture(prev, uv);
    vec3 c = clamp(color.rgb, 0.0, 1.0);

    // Lift moves black toward `lift` while leaving white in place
    c = gain * (c + lift * (1.0 - c));
    c = pow(max(c, 0.0), 1.0 / gamma);

    // Contrast pivots around middle gray
    c = (c - 0.5) * contrast + 0.5;

    // Saturation blends between the color and its luminance
    float luma = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(vec3(luma), c, saturation);

    // Alpha carries the outline mask, so it passes through
    frag_color = vec4(c, color.a);
}
