use glow::HasContext;

use crate::procgen::mesh::{Instance, Mesh};

/// Floats per vertex, which are position, normal, color, and emissive
const VERTEX_FLOATS: usize = 3 + 3 + 3 + 1 + 3 + 1;
/// The instance matrix fills four attribute slots starting here
const INSTANCE_ATTRIB: u32 = 4;
/// The instance tint comes right after the matrix
const TINT_ATTRIB: u32 = 8;
/// Floats per instance, which are the matrix and the tint
const INSTANCE_FLOATS: usize = 16 + 3;

/// Owns the GL buffers for one `Mesh` drawn many times with
/// `glDrawElementsInstanced`. Each instance has its own model matrix and tint.
pub struct GpuMesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    ebo: glow::Buffer,
    instance_vbo: glow::Buffer,
    index_count: i32,
    instance_count: i32,
}

impl GpuMesh {
    /// Uploads `mesh` with no instances. Call `upload_instances` before drawing.
    pub fn new(gl: &glow::Context, mesh: &Mesh) -> Self {
        // Interleave the separate attribute lists into one buffer
        let mut vertices = Vec::with_capacity(mesh.vertex_count() * VERTEX_FLOATS);
        for i in 0..mesh.vertex_count() {
            vertices.extend_from_slice(&mesh.positions[i].to_array());
            vertices.extend_from_slice(&mesh.normals[i].to_array());
            vertices.extend_from_slice(&mesh.colors[i].to_array());
            vertices.push(mesh.emissive[i]);
            vertices.extend_from_slice(&mesh.paint[i].to_array());
            vertices.push(mesh.mask[i]);
        }

        unsafe {
            let vao = gl.create_vertex_array().expect("failed to create VAO");
            let vbo = gl.create_buffer().expect("failed to create VBO");
            let ebo = gl.create_buffer().expect("failed to create EBO");
            let instance_vbo = gl.create_buffer().expect("failed to create VBO");

            gl.bind_vertex_array(Some(vao));

            // Per-vertex attributes
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&vertices),
                glow::STATIC_DRAW,
            );
            let stride = (VERTEX_FLOATS * 4) as i32;
            // Locations 4 to 8 hold instance data, so paint and mask use 9 and 10
            let attributes = [
                (0, 3, 0),
                (1, 3, 3),
                (2, 3, 6),
                (3, 1, 9),
                (9, 3, 10),
                (10, 1, 13),
            ];
            for (location, size, offset) in attributes {
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(
                    location,
                    size,
                    glow::FLOAT,
                    false,
                    stride,
                    offset * 4,
                );
            }

            // The element buffer binding is stored in the VAO
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytemuck::cast_slice(&mesh.indices),
                glow::STATIC_DRAW,
            );

            // Per-instance mat4, one column per attribute slot, then the
            // tint, advancing once per instance instead of once per vertex
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(instance_vbo));
            let stride = (INSTANCE_FLOATS * 4) as i32;
            for column in 0..4 {
                let location = INSTANCE_ATTRIB + column;
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(
                    location,
                    4,
                    glow::FLOAT,
                    false,
                    stride,
                    (column * 4 * 4) as i32,
                );
                gl.vertex_attrib_divisor(location, 1);
            }
            gl.enable_vertex_attrib_array(TINT_ATTRIB);
            gl.vertex_attrib_pointer_f32(TINT_ATTRIB, 3, glow::FLOAT, false, stride, 16 * 4);
            gl.vertex_attrib_divisor(TINT_ATTRIB, 1);

            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);

            GpuMesh {
                vao,
                vbo,
                ebo,
                instance_vbo,
                index_count: mesh.indices.len() as i32,
                instance_count: 0,
            }
        }
    }

    /// Replaces the instances
    pub fn upload_instances(&mut self, gl: &glow::Context, instances: &[Instance]) {
        let mut data: Vec<f32> = Vec::with_capacity(instances.len() * INSTANCE_FLOATS);
        for instance in instances {
            data.extend_from_slice(&instance.transform.to_cols_array());
            data.extend_from_slice(&instance.tint.to_array());
        }
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.instance_vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&data),
                glow::STATIC_DRAW,
            );
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
        self.instance_count = instances.len() as i32;
    }

    /// Draws every instance in one call. The caller binds the shader.
    pub fn draw(&self, gl: &glow::Context) {
        if self.instance_count == 0 || self.index_count == 0 {
            return;
        }
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_elements_instanced(
                glow::TRIANGLES,
                self.index_count,
                glow::UNSIGNED_INT,
                0,
                self.instance_count,
            );
            gl.bind_vertex_array(None);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
            gl.delete_buffer(self.instance_vbo);
        }
    }
}
