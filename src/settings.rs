#[derive(Default)]
pub struct Settings {
    pub scene_file_path: String,
    pub shape_parameter1: i32,
    pub shape_parameter2: i32,
    pub near_plane: f32,
    pub far_plane: f32,
}

impl Settings {
    pub fn new() -> Self {
        Settings {
            shape_parameter1: 1,
            shape_parameter2: 1,
            near_plane: 1.0,
            far_plane: 1.0,
            ..Default::default()
        }
    }
}
