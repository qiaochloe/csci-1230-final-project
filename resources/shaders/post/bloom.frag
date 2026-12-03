#version 330 core

// One step of a separable Gaussian blur

in vec2 uv;
out vec4 frag_color;

// The scene on the first step, then the previous blur step
uniform sampler2D source;

// One texel of the output along the blur axis, and zero along the other
uniform vec2 direction;

// Set on the first step only, to keep just the bright parts of the scene
uniform bool keep_bright;
uniform float threshold;

// Gaussian weights for the center sample and 4 samples on each side
const float WEIGHTS[5] = float[](0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216);

vec3 tap(vec2 at) {
    vec3 c = texture(source, at).rgb;
    if (keep_bright) {
        float brightness = max(c.r, max(c.g, c.b));
        c *= max(brightness - threshold, 0.0) / max(brightness, 1e-4);
    }
    return c;
}

void main() {
    vec3 color = tap(uv) * WEIGHTS[0];
    for (int i = 1; i < 5; i++) {
        vec2 offset = direction * float(i);
        color += (tap(uv + offset) + tap(uv - offset)) * WEIGHTS[i];
    }
    frag_color = vec4(color, 1.0);
}
