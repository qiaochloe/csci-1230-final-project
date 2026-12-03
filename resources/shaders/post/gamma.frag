#version 330 core

in vec2 uv;
out vec4 frag_color;

// Output of the previous pass
uniform sampler2D prev;

void main() {
    vec4 color = texture(prev, uv);
    // Linear to display gamma
    frag_color = vec4(pow(max(color.rgb, 0.0), vec3(1.0 / 2.2)), 1.0);
}
