/// What the composite pass shows
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ViewMode {
    #[default]
    Color = 0,
    Depth = 1,
    Normals = 2,
}

/// Post-processing pass toggles and parameters
#[derive(Clone, Copy)]
pub struct PostSettings {
    pub tonemap: bool,
    pub exposure: f32,
    pub view_mode: ViewMode,
}

impl Default for PostSettings {
    fn default() -> Self {
        PostSettings {
            tonemap: false,
            exposure: 1.0,
            view_mode: ViewMode::Color,
        }
    }
}

#[derive(Default)]
pub struct Settings {
    pub scene_file_path: String,
    pub shape_parameter1: i32,
    pub shape_parameter2: i32,
    pub near_plane: f32,
    pub far_plane: f32,
    pub post: PostSettings,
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
