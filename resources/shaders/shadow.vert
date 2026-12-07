#version 330 core

// Depth from the sun. Uses the same attribute locations as scene.vert, so
// the instanced meshes draw with either shader unchanged

layout(location = 0) in vec3 vertex_pos;
// Per-instance model matrix, filling locations 4 to 7
layout(location = 4) in mat4 instance_matrix;

// Spins the whole asteroid. Applied after each instance matrix
uniform mat4 model_matrix;
uniform mat4 light_space;

void main() {
    gl_Position = light_space * model_matrix * instance_matrix * vec4(vertex_pos, 1.0);
}
