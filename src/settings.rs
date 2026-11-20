#[derive(Default)]
pub struct Settings {
    pub scene_file_path: String,
    pub shape_parameter1: i32,
    pub shape_parameter2: i32,
    pub near_plane: f32,
    pub far_plane: f32,
    pub per_pixel_filter: bool,
    pub kernel_based_filter: bool,
    pub extra_credit1: bool,
    pub extra_credit2: bool,
    pub extra_credit3: bool,
    pub extra_credit4: bool,

    // Ray tracer settings. These feed `raytrace::config::ini_from_settings` and
    // have no effect on the rasterizer
    pub rt_width: i32,
    pub rt_height: i32,
    pub rt_shadows: bool,
    pub rt_reflect: bool,
    pub rt_refract: bool,
    pub rt_texture: bool,
    pub rt_super_sample: bool,
    pub rt_max_depth: i32,
    pub rt_samples_per_pixel: i32,
}

impl Settings {
    pub fn new() -> Self {
        Settings {
            shape_parameter1: 1,
            shape_parameter2: 1,
            near_plane: 1.0,
            far_plane: 1.0,

            // 1024 by 768 is 4 by 3, matching ASPECT_RATIO, so a ray traced
            // image frames the scene exactly like the viewport does
            rt_width: 1024,
            rt_height: 768,
            rt_shadows: true,
            rt_reflect: true,
            rt_max_depth: 4,
            rt_samples_per_pixel: 4,
            ..Default::default()
        }
    }
}
