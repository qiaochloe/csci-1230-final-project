use crate::realtime::{
    BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings,
};

/// What the composite pass shows
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ViewMode {
    #[default]
    Color = 0,
    Depth = 1,
    Normals = 2,
    Edges = 3,
    Bloom = 4,
}

/// Settings for each post-processing pass, plus the debug view
#[derive(Clone, Copy, Default)]
pub struct PostSettings {
    pub outline: OutlineSettings,
    pub bloom: BloomSettings,
    pub tonemap: TonemapSettings,
    pub grade: GradeSettings,
    pub stars: StarSettings,
    pub view_mode: ViewMode,
}

#[derive(Default)]
pub struct Settings {
    pub scene_file_path: String,
    pub shape_parameter1: i32,
    pub shape_parameter2: i32,
    pub near_plane: f32,
    pub far_plane: f32,
    pub post: PostSettings,
    pub spin: bool,
}

impl Settings {
    pub fn new() -> Self {
        let mut post = PostSettings::default();
        post.grade.enabled = true;
        post.grade.star_birbs();
        Settings {
            shape_parameter1: 1,
            shape_parameter2: 1,
            near_plane: 1.0,
            far_plane: 1.0,
            spin: true,
            post,
            ..Default::default()
        }
    }
}
