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

impl ViewMode {
    pub const ALL: [ViewMode; 5] = [
        ViewMode::Color,
        ViewMode::Depth,
        ViewMode::Normals,
        ViewMode::Edges,
        ViewMode::Bloom,
    ];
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

pub struct Settings {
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
            near_plane: 0.1,
            far_plane: 100.0,
            spin: true,
            post,
        }
    }
}
