#version 330 core

in vec2 uv;
out vec4 frag_color;

// Output of the previous pass
uniform sampler2D prev;
// Blurred bright parts of the scene
uniform sampler2D bloom;

uniform float intensity;

void main() {
    vec4 color = texture(prev, uv);
    // Alpha carries the outline mask, so it passes through
    frag_color = vec4(color.rgb + intensity * texture(bloom, uv).rgb, color.a);
}
