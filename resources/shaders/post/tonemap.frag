#version 330 core

in vec2 uv;
out vec4 frag_color;

// Output of the previous pass
uniform sampler2D prev;

uniform float exposure;

void main() {
    vec4 color = texture(prev, uv);
    vec3 hdr = color.rgb * exposure;

    // Reinhard maps [0, inf) into [0, 1)
    frag_color = vec4(hdr / (hdr + vec3(1.0)), 1.0);
}
