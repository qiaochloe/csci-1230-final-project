#version 330 core

in vec2 uv;
out vec4 frag_color;

uniform sampler2D prev;
uniform sampler2D scene_normal;
uniform sampler2D scene_depth;
uniform sampler2D bloom;

uniform float near;
uniform float far;

// 0 is the final color
// 1 is linear depth
// 2 is view-space normals
// 3 is the outline edge mask, carried in alpha
// 4 is the bloom glow alone
uniform int view_mode;

// Distance from the camera, recovered from the nonlinear depth buffer value
float linear_depth(float d) {
    float z = d * 2.0 - 1.0;
    return 2.0 * near * far / (far + near - z * (far - near));
}

void main() {
    float d = texture(scene_depth, uv).r;

    if (view_mode == 1) {
        // Log scale keeps nearby detail visible when far is large
        float t = log(linear_depth(d) / near) / log(far / near);
        frag_color = vec4(vec3(d == 1.0 ? 1.0 : t), 1.0);
    } else if (view_mode == 2) {
        vec3 n = texture(scene_normal, uv).xyz;
        frag_color = vec4(d == 1.0 ? vec3(0.0) : n * 0.5 + 0.5, 1.0);
    } else if (view_mode == 4) {
        // Reinhard keeps glow brighter than 1 readable
        vec3 b = texture(bloom, uv).rgb;
        frag_color = vec4(b / (b + vec3(1.0)), 1.0);
    } else if (view_mode == 3) {
        frag_color = vec4(vec3(texture(prev, uv).a), 1.0);
    } else {
        frag_color = vec4(clamp(texture(prev, uv).rgb, 0.0, 1.0), 1.0);
    }
}
