use glow::{HasContext, Program, UniformLocation};

/// Uniforms of the shader that draws generated, instanced geometry
#[derive(Default)]
pub(super) struct SceneUniformLocations {
    pub(super) model_matrix: Option<UniformLocation>,
    pub(super) view_matrix: Option<UniformLocation>,
    pub(super) proj_matrix: Option<UniformLocation>,
    pub(super) sun_dir: Option<UniformLocation>,
    pub(super) sun_color: Option<UniformLocation>,
    pub(super) ambient_color: Option<UniformLocation>,
}

impl SceneUniformLocations {
    /// `gl` must have `shader` successfully linked already
    pub(super) unsafe fn load(gl: &glow::Context, shader: Program) -> Self {
        unsafe {
            SceneUniformLocations {
                model_matrix: gl.get_uniform_location(shader, "model_matrix"),
                view_matrix: gl.get_uniform_location(shader, "view_matrix"),
                proj_matrix: gl.get_uniform_location(shader, "projection_matrix"),
                sun_dir: gl.get_uniform_location(shader, "sun_dir"),
                sun_color: gl.get_uniform_location(shader, "sun_color"),
                ambient_color: gl.get_uniform_location(shader, "ambient_color"),
            }
        }
    }
}
