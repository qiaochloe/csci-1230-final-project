#version 330 core

in vec2 uv;
out vec4 frag_color;

// The smaller level being enlarged. The result is added onto the larger one
uniform sampler2D prev;
uniform vec2 src_texel;

// How far the glow spreads
uniform float radius;

vec3 tap(float x, float y) {
    return texture(prev, uv + vec2(x, y) * src_texel * radius).rgb;
}

// 3x3 tent filter
void main() {
    vec3 color = tap(-1.0, 1.0) + 2.0 * tap(0.0, 1.0) + tap(1.0, 1.0)
        + 2.0 * tap(-1.0, 0.0) + 4.0 * tap(0.0, 0.0) + 2.0 * tap(1.0, 0.0)
        + tap(-1.0, -1.0) + 2.0 * tap(0.0, -1.0) + tap(1.0, -1.0);
    frag_color = vec4(color / 16.0, 1.0);
}
