#version 330 core

// Per-vertex attributes
layout(location = 0) in vec3 vertex_pos;
layout(location = 1) in vec3 vertex_norm;
layout(location = 2) in vec3 vertex_color;
layout(location = 3) in float vertex_emissive;

// Per-instance model matrix, filling locations 4 to 7
layout(location = 4) in mat4 instance_matrix;
// Per-instance color multiplier
layout(location = 8) in vec3 instance_tint;

// Paint shown over the vertex color where the mask passes 0.5
layout(location = 9) in vec3 vertex_paint;
layout(location = 10) in float vertex_mask;

out vec3 world_pos;
out vec3 world_norm;
out vec3 view_norm;
out vec3 color;
out float emissive;
out vec3 paint;
out float mask;
out vec4 light_space_pos;

// Spins the whole asteroid. Applied after each instance matrix
uniform mat4 model_matrix;
uniform mat4 view_matrix;
uniform mat4 projection_matrix;
// Moves world space into the shadow map's clip space
uniform mat4 light_space;

void main() {
    mat4 model = model_matrix * instance_matrix;
    vec4 world = model * vec4(vertex_pos, 1.0);
    world_pos = world.xyz;

    // Normals transform by the inverse transpose
    mat3 normal_matrix = transpose(inverse(mat3(model)));
    world_norm = normalize(normal_matrix * vertex_norm);
    view_norm = mat3(view_matrix) * world_norm;

    color = vertex_color * instance_tint;
    emissive = vertex_emissive;
    paint = vertex_paint * instance_tint;
    mask = vertex_mask;
    light_space_pos = light_space * world;

    gl_Position = projection_matrix * view_matrix * world;
}
