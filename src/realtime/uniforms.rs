use glow::{HasContext, Program, UniformLocation};

#[derive(Default)]
pub(super) struct UniformLocations {
    pub(super) model_matrix: Option<UniformLocation>,
    pub(super) normal_matrix: Option<UniformLocation>,
    pub(super) view_matrix: Option<UniformLocation>,
    pub(super) proj_matrix: Option<UniformLocation>,
    pub(super) ka: Option<UniformLocation>,
    pub(super) kd: Option<UniformLocation>,
    pub(super) ks: Option<UniformLocation>,
    pub(super) shininess: Option<UniformLocation>,
    pub(super) light_pos: Option<UniformLocation>,
    pub(super) light_dir: Option<UniformLocation>,
    pub(super) light_color: Option<UniformLocation>,
    pub(super) light_function: Option<UniformLocation>,
    pub(super) light_angle: Option<UniformLocation>,
    pub(super) light_penumbra: Option<UniformLocation>,
    pub(super) light_type: Option<UniformLocation>,
    pub(super) num_lights: Option<UniformLocation>,
    pub(super) camera_pos: Option<UniformLocation>,
    pub(super) c_ambient: Option<UniformLocation>,
    pub(super) c_diffuse: Option<UniformLocation>,
    pub(super) c_specular: Option<UniformLocation>,
    pub(super) c_emissive: Option<UniformLocation>,
}

impl UniformLocations {
    /// Looks up every uniform location by name.
    /// `gl` must have `shader` successfully linked already.
    pub(super) unsafe fn load(gl: &glow::Context, shader: Program) -> Self {
        unsafe {
            UniformLocations {
                model_matrix: gl.get_uniform_location(shader, "model_matrix"),
                normal_matrix: gl.get_uniform_location(shader, "normal_matrix"),
                view_matrix: gl.get_uniform_location(shader, "view_matrix"),
                proj_matrix: gl.get_uniform_location(shader, "projection_matrix"),
                ka: gl.get_uniform_location(shader, "ka"),
                kd: gl.get_uniform_location(shader, "kd"),
                ks: gl.get_uniform_location(shader, "ks"),
                shininess: gl.get_uniform_location(shader, "shininess"),
                light_pos: gl.get_uniform_location(shader, "light_pos[0]"),
                light_dir: gl.get_uniform_location(shader, "light_dir[0]"),
                light_color: gl.get_uniform_location(shader, "light_color[0]"),
                light_function: gl.get_uniform_location(shader, "light_function[0]"),
                light_angle: gl.get_uniform_location(shader, "light_angle[0]"),
                light_penumbra: gl.get_uniform_location(shader, "light_penumbra[0]"),
                light_type: gl.get_uniform_location(shader, "light_type[0]"),
                num_lights: gl.get_uniform_location(shader, "num_lights"),
                camera_pos: gl.get_uniform_location(shader, "camera_pos"),
                c_ambient: gl.get_uniform_location(shader, "c_ambient"),
                c_diffuse: gl.get_uniform_location(shader, "c_diffuse"),
                c_specular: gl.get_uniform_location(shader, "c_specular"),
                c_emissive: gl.get_uniform_location(shader, "c_emissive"),
            }
        }
    }
}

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
