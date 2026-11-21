#version 330 core

in vec2 uv;
out vec4 frag_color;

uniform sampler2D prev;
uniform sampler2D scene_normal;
uniform sampler2D scene_depth;

uniform vec2 texel_size;
uniform float near;
uniform float far;

// Distance in pixels between Sobel samples
uniform float thickness;
// Edge strength needed before a line appears
uniform float depth_threshold;
uniform float normal_threshold;
// How much the surface color is darkened along a line
uniform float darken;

// Sobel kernels, indexed row by row from the top left
const float KX[9] = float[](-1.0, 0.0, 1.0, -2.0, 0.0, 2.0, -1.0, 0.0, 1.0);
const float KY[9] = float[](1.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, -2.0, -1.0);

float linear_depth(vec2 at) {
    float z = texture(scene_depth, at).r * 2.0 - 1.0;
    return 2.0 * near * far / (far + near - z * (far - near));
}

// Turns a gradient into a 0 to 1 edge with a slightly soft threshold
float edge(float gradient, float threshold) {
    return smoothstep(threshold * 0.8, threshold * 1.2, gradient);
}

void main() {
    vec4 color = texture(prev, uv);

    // Background has no surface to outline
    if (texture(scene_depth, uv).r == 1.0) {
        frag_color = vec4(color.rgb, 0.0);
        return;
    }

    float center_depth = linear_depth(uv);
    float depth_gx = 0.0;
    float depth_gy = 0.0;
    vec3 normal_gx = vec3(0.0);
    vec3 normal_gy = vec3(0.0);

    for (int i = 0; i < 9; i++) {
        vec2 offset = vec2(i % 3 - 1, 1 - i / 3) * texel_size * thickness;
        vec2 at = uv + offset;

        // Dividing by the center depth makes the threshold the same up close
        // and far away
        float d = linear_depth(at) / center_depth;
        depth_gx += KX[i] * d;
        depth_gy += KY[i] * d;

        vec3 n = texture(scene_normal, at).xyz;
        normal_gx += KX[i] * n;
        normal_gy += KY[i] * n;
    }

    float depth_edge = edge(length(vec2(depth_gx, depth_gy)), depth_threshold);
    float normal_edge = edge(
        sqrt(dot(normal_gx, normal_gx) + dot(normal_gy, normal_gy)),
        normal_threshold
    );
    float e = max(depth_edge, normal_edge);

    // Lines are a darker shade of the surface. Alpha carries the
    // edge mask so the composite pass can show it
    frag_color = vec4(mix(color.rgb, color.rgb * darken, e), e);
}
