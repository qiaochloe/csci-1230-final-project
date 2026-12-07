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

/// Uniforms of the toon shader that draws generated, instanced geometry
#[derive(Default)]
pub(super) struct SceneUniformLocations {
    pub(super) model_matrix: Option<UniformLocation>,
    pub(super) view_matrix: Option<UniformLocation>,
    pub(super) proj_matrix: Option<UniformLocation>,
    pub(super) light_space: Option<UniformLocation>,
    pub(super) camera_pos: Option<UniformLocation>,
    pub(super) sun_dir: Option<UniformLocation>,
    pub(super) sun_color: Option<UniformLocation>,
    pub(super) shade_color: Option<UniformLocation>,
    pub(super) toon_bands: Option<UniformLocation>,
    pub(super) toon_threshold: Option<UniformLocation>,
    pub(super) rim_color: Option<UniformLocation>,
    pub(super) rim_power: Option<UniformLocation>,
    pub(super) rim_strength: Option<UniformLocation>,
    pub(super) emissive_strength: Option<UniformLocation>,
    pub(super) shadow_map: Option<UniformLocation>,
    pub(super) shadows_enabled: Option<UniformLocation>,
    pub(super) pcf_radius: Option<UniformLocation>,
    pub(super) shadow_bias_min: Option<UniformLocation>,
    pub(super) shadow_bias_slope: Option<UniformLocation>,
}

impl SceneUniformLocations {
    /// `gl` must have `shader` successfully linked already
    pub(super) unsafe fn load(gl: &glow::Context, shader: Program) -> Self {
        let loc = |name: &str| unsafe { gl.get_uniform_location(shader, name) };
        SceneUniformLocations {
            model_matrix: loc("model_matrix"),
            view_matrix: loc("view_matrix"),
            proj_matrix: loc("projection_matrix"),
            light_space: loc("light_space"),
            camera_pos: loc("camera_pos"),
            sun_dir: loc("sun_dir"),
            sun_color: loc("sun_color"),
            shade_color: loc("shade_color"),
            toon_bands: loc("toon_bands"),
            toon_threshold: loc("toon_threshold"),
            rim_color: loc("rim_color"),
            rim_power: loc("rim_power"),
            rim_strength: loc("rim_strength"),
            emissive_strength: loc("emissive_strength"),
            shadow_map: loc("shadow_map"),
            shadows_enabled: loc("shadows_enabled"),
            pcf_radius: loc("pcf_radius"),
            shadow_bias_min: loc("shadow_bias_min"),
            shadow_bias_slope: loc("shadow_bias_slope"),
        }
    }
}

/// Uniforms of the depth-only shader for the shadow pass
#[derive(Default)]
pub(super) struct ShadowUniformLocations {
    pub(super) model_matrix: Option<UniformLocation>,
    pub(super) light_space: Option<UniformLocation>,
}

impl ShadowUniformLocations {
    /// `gl` must have `shader` successfully linked already
    pub(super) unsafe fn load(gl: &glow::Context, shader: Program) -> Self {
        unsafe {
            ShadowUniformLocations {
                model_matrix: gl.get_uniform_location(shader, "model_matrix"),
                light_space: gl.get_uniform_location(shader, "light_space"),
            }
        }
    }
}
