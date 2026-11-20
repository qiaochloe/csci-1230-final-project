use glow::HasContext;

/// Owns the GL buffers for one tessellated primitive.
/// Shapes are rebuilt whenever the tessellation parameters change.
pub struct Shape {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    vertex_count: i32,
}

impl Shape {
    /// `vertex_data` is a flat list of interleaved vec3 positions
    /// and normals
    pub fn new(gl: &glow::Context, vertex_data: &[f32]) -> Self {
        unsafe {
            // Get id of vao and vbo
            let vao = gl.create_vertex_array().expect("failed to create VAO");
            let vbo = gl.create_buffer().expect("failed to create VBO");

            // Bind vao and vbo
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));

            // Bind the vertex data
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(vertex_data),
                glow::STATIC_DRAW,
            );

            // Enable and define attribute 0 for positions
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 6 * 4, 0);

            // Enable and define attribute 1 for normals
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, 6 * 4, 3 * 4);

            // Clean up bindings
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            Shape {
                vao,
                vbo,
                vertex_count: (vertex_data.len() / 6) as i32,
            }
        }
    }

    pub fn draw(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, self.vertex_count);
            gl.bind_vertex_array(None);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
        }
    }
}
