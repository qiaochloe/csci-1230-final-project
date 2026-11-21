#version 330 core

in vec2 uv;
out vec4 frag_color;

// Output of the previous pass
uniform sampler2D prev;

uniform float exposure;

void main() {
    vec3 hdr = texture(prev, uv).rgb * exposure;

    // Reinhard maps [0, inf) into [0, 1)
    vec3 mapped = hdr / (hdr + vec3(1.0));

    // Linear to display gamma
    frag_color = vec4(pow(mapped, vec3(1.0 / 2.2)), 1.0);
}
