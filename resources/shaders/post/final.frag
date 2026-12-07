#version 330 core

// Turns the HDR scene into the image on screen.
//
// The steps run in this order:
// 1. Bloom adds the glow
// 2. Tonemapping squeezes HDR into the 0 to 1 display range
// 3. Gamma encodes linear values for the monitor
// 4. Outlines darken edges
// 5. Color grading sets the mood on the final display values
// 6. The view mode picks what to show, which may be a debug view

in vec2 uv;
out vec4 frag_color;

uniform sampler2D source;       // HDR scene color
uniform sampler2D scene_normal; // View space normals
uniform sampler2D scene_depth;  // Nonlinear depth buffer
uniform sampler2D bloom;        // Blurred bright parts of the scene
uniform sampler2D shadow_map;   // Depth from the sun

uniform float near;
uniform float far;

// Bloom
uniform bool bloom_enabled;
uniform float bloom_intensity;

// Tonemapping and gamma
uniform bool tonemap_enabled;
uniform float exposure;
uniform bool gamma_enabled;

// Outlines
uniform bool outline_enabled;
uniform vec2 texel_size;
uniform float thickness;        // Distance in pixels between Sobel samples
uniform float depth_threshold;  // Edge strength needed before a line appears
uniform float normal_threshold;
uniform float darken;           // How much the surface is darkened on a line

// Color grading
uniform bool grade_enabled;
uniform vec3 lift;              // Raises the shadows
uniform vec3 gamma;             // Bends the midtones
uniform vec3 gain;              // Scales the highlights
uniform float saturation;
uniform float contrast;

// View mode
// 0: Final output
// 1: Linear depth
// 2: View space normals
// 3: Outline edge mask
// 4: Only bloom glow
// 5: Shadow map
uniform int view_mode;

// Distance from the camera, recovered from the nonlinear depth buffer value
float linear_depth(vec2 at) {
    float z = texture(scene_depth, at).r * 2.0 - 1.0;
    return 2.0 * near * far / (far + near - z * (far - near));
}

// Sobel kernels, indexed row by row from the top left
const float KX[9] = float[](-1.0, 0.0, 1.0, -2.0, 0.0, 2.0, -1.0, 0.0, 1.0);
const float KY[9] = float[](1.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, -2.0, -1.0);

// Turns a gradient into a 0 to 1 edge with a slightly soft threshold
float soft_edge(float gradient, float threshold) {
    return smoothstep(threshold * 0.8, threshold * 1.2, gradient);
}

// How strongly this pixel sits on an edge, from 0 to 1.
// Runs Sobel on depth to find silhouettes and on normals to find creases.
float edge() {
    // Background has no surface to outline
    if (texture(scene_depth, uv).r == 1.0) {
        return 0.0;
    }

    float center_depth = linear_depth(uv);
    vec2 depth_g = vec2(0.0);
    vec3 normal_gx = vec3(0.0);
    vec3 normal_gy = vec3(0.0);

    for (int i = 0; i < 9; i++) {
        vec2 at = uv + vec2(i % 3 - 1, 1 - i / 3) * texel_size * thickness;

        // Dividing by the center depth makes the threshold the same up
        // close and far away
        float d = linear_depth(at) / center_depth;
        depth_g += vec2(KX[i], KY[i]) * d;

        vec3 n = texture(scene_normal, at).xyz;
        normal_gx += KX[i] * n;
        normal_gy += KY[i] * n;
    }

    float depth_edge = soft_edge(length(depth_g), depth_threshold);
    float normal_edge = soft_edge(
        sqrt(dot(normal_gx, normal_gx) + dot(normal_gy, normal_gy)),
        normal_threshold
    );
    return max(depth_edge, normal_edge);
}

// Lift, gamma, and gain per channel, then contrast and saturation
vec3 grade(vec3 c) {
    c = clamp(c, 0.0, 1.0);

    // Lift moves black toward `lift` while leaving white in place
    c = gain * (c + lift * (1.0 - c));
    c = pow(max(c, 0.0), 1.0 / gamma);

    // Contrast pivots around middle gray
    c = (c - 0.5) * contrast + 0.5;

    // Saturation blends between the color and its luminance
    float luma = dot(c, vec3(0.2126, 0.7152, 0.0722));
    return mix(vec3(luma), c, saturation);
}

void main() {
    // Handle debug modes
    if (view_mode == 1) {
        // Log scale keeps nearby detail visible when far is large
        float d = texture(scene_depth, uv).r;
        float t = log(linear_depth(uv) / near) / log(far / near);
        frag_color = vec4(vec3(d == 1.0 ? 1.0 : t), 1.0);
        return;
    }
    if (view_mode == 2) {
        bool background = texture(scene_depth, uv).r == 1.0;
        vec3 n = texture(scene_normal, uv).xyz;
        frag_color = vec4(background ? vec3(0.0) : n * 0.5 + 0.5, 1.0);
        return;
    }
    if (view_mode == 3) {
        frag_color = vec4(vec3(edge()), 1.0);
        return;
    }
    if (view_mode == 4) {
        // Reinhard keeps glow brighter than 1 readable
        vec3 b = texture(bloom, uv).rgb;
        frag_color = vec4(b / (b + 1.0), 1.0);
        return;
    }
    if (view_mode == 5) {
        // The map is square, so fit it inside the view with bars on the
        // longer side instead of stretching it
        vec2 size = vec2(textureSize(source, 0));
        float aspect = size.x / size.y;
        vec2 at = aspect >= 1.0
            ? vec2((uv.x - 0.5) * aspect + 0.5, uv.y)
            : vec2(uv.x, (uv.y - 0.5) / aspect + 0.5);
        bool inside = all(greaterThanEqual(at, vec2(0.0))) && all(lessThanEqual(at, vec2(1.0)));
        frag_color = vec4(inside ? vec3(texture(shadow_map, at).r) : vec3(0.0), 1.0);
        return;
    }

    vec3 c = texture(source, uv).rgb;

    // Bloom
    if (bloom_enabled) {
        c += bloom_intensity * texture(bloom, uv).rgb;
    }

    // Reinhard tonemapping maps [0, inf) into [0, 1)
    if (tonemap_enabled) {
        c *= exposure;
        c = c / (c + 1.0);
    }

    // Linear to display gamma
    if (gamma_enabled) {
        c = pow(max(c, 0.0), vec3(1.0 / 2.2));
    }

    // Lines are a darker shade of the surface, not black
    if (outline_enabled) {
        c = mix(c, c * darken, edge());
    }

    // Color grading
    if (grade_enabled) {
        c = grade(c);
    }

    frag_color = vec4(clamp(c, 0.0, 1.0), 1.0);
}
