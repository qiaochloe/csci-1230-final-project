#version 330 core

in vec2 uv;
out vec4 frag_color;

// The larger level being shrunk
uniform sampler2D prev;
uniform vec2 src_texel;

// Only the first level keeps just the bright parts
uniform bool prefilter;
uniform float threshold;
uniform float knee;

// Fades in pixels near the threshold instead of cutting them off
vec3 soft_threshold(vec3 c) {
    float brightness = max(c.r, max(c.g, c.b));
    float soft = clamp(brightness - threshold + knee, 0.0, 2.0 * knee);
    soft = soft * soft / (4.0 * knee + 1e-4);
    float keep = max(soft, brightness - threshold) / max(brightness, 1e-4);
    return c * keep;
}

vec3 tap(float x, float y) {
    return texture(prev, uv + vec2(x, y) * src_texel).rgb;
}

// 13 taps in overlapping boxes, which avoids flickering as things move
void main() {
    vec3 a = tap(-2.0, 2.0);
    vec3 b = tap(0.0, 2.0);
    vec3 c = tap(2.0, 2.0);
    vec3 d = tap(-2.0, 0.0);
    vec3 e = tap(0.0, 0.0);
    vec3 f = tap(2.0, 0.0);
    vec3 g = tap(-2.0, -2.0);
    vec3 h = tap(0.0, -2.0);
    vec3 i = tap(2.0, -2.0);
    vec3 j = tap(-1.0, 1.0);
    vec3 k = tap(1.0, 1.0);
    vec3 l = tap(-1.0, -1.0);
    vec3 m = tap(1.0, -1.0);

    vec3 color = e * 0.125
        + (a + c + g + i) * 0.03125
        + (b + d + f + h) * 0.0625
        + (j + k + l + m) * 0.125;

    if (prefilter) {
        color = soft_threshold(color);
    }
    frag_color = vec4(max(color, vec3(0.0)), 1.0);
}
