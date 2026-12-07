use glam::{Mat4, Vec3};
use glow::{HasContext, Program, VertexArray};

use crate::utils::shaderloader::ShaderLoader;

/// Brightness of the sun disc. Well above the bloom threshold so it glows
const SUN_COLOR: Vec3 = Vec3::new(6.0, 5.0, 3.6);

/// Angular radius of the sun disc in degrees
const SUN_RADIUS_DEGREES: f32 = 3.0;

/// Fullscreen background for the scene pass. Fills the screen with the
/// space color and draws a sun disc in the sky
pub(super) struct Sky {
    program: Program,
    /// Core profile needs a bound VAO to draw, even with no attributes
    vao: VertexArray,
}

impl Sky {
    pub(super) fn new(gl: &glow::Context) -> Self {
        let program = ShaderLoader::create_shader_program(
            gl,
            "resources/shaders/post/fullscreen.vert",
            "resources/shaders/sky.frag",
        )
        .unwrap_or_else(|e| panic!("failed to build sky shader: {e}"));
        let vao = unsafe { gl.create_vertex_array().expect("failed to create VAO") };
        Sky { program, vao }
    }

    /// Draws into the bound scene targets. Writes no depth, so all
    /// geometry drawn after covers it
    pub(super) fn draw(
        &self,
        gl: &glow::Context,
        view_proj: Mat4,
        camera_pos: Vec3,
        sun_disc_dir: Vec3,
        background: Vec3,
        show_sun: bool,
    ) {
        let inv_view_proj = view_proj.inverse();
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            gl.use_program(Some(self.program));

            let loc = |name: &str| gl.get_uniform_location(self.program, name);
            gl.uniform_matrix_4_f32_slice(
                loc("inv_view_proj").as_ref(),
                false,
                &inv_view_proj.to_cols_array(),
            );
            gl.uniform_3_f32_slice(loc("camera_pos").as_ref(), &camera_pos.to_array());
            gl.uniform_3_f32_slice(
                loc("sun_disc_dir").as_ref(),
                &sun_disc_dir.normalize().to_array(),
            );
            gl.uniform_3_f32_slice(loc("background").as_ref(), &background.to_array());
            gl.uniform_3_f32_slice(loc("sun_color").as_ref(), &SUN_COLOR.to_array());
            gl.uniform_1_f32(
                loc("sun_cos_radius").as_ref(),
                SUN_RADIUS_DEGREES.to_radians().cos(),
            );
            gl.uniform_1_i32(loc("show_sun").as_ref(), show_sun as i32);

            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);

            gl.use_program(None);
            gl.depth_mask(true);
            gl.enable(glow::DEPTH_TEST);
        }
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
            gl.delete_vertex_array(self.vao);
        }
    }
}
