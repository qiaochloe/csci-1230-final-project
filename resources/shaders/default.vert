#version 330 core

layout(location = 0) in vec3 vertex_pos;
layout(location = 1) in vec3 vertex_norm;

// Pass world_pos and world_norm to the fragment shader
out vec3 world_pos;
out vec3 world_norm;

// View-space normal
out vec3 view_norm;

uniform mat4 model_matrix;
uniform mat4 view_matrix;
uniform mat4 projection_matrix;
uniform mat3 normal_matrix;

void main() {
    // Compute the world-space position and normal
    world_pos = vec3(model_matrix * vec4(vertex_pos, 1.0));
    world_norm = normalize(normal_matrix * vertex_norm);
    view_norm = mat3(view_matrix) * world_norm;

    // Set gl_Position to the object space position transformed to clip space
    gl_Position = projection_matrix * view_matrix * model_matrix * vec4(vertex_pos, 1.0);
}
