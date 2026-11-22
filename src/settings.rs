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

/// Post-processing pass toggles and parameters
#[derive(Clone, Copy)]
pub struct PostSettings {
    pub outline: bool,
    pub outline_thickness: f32,
    pub depth_threshold: f32,
    pub normal_threshold: f32,
    pub outline_darken: f32,
    pub bloom: bool,
    pub bloom_threshold: f32,
    pub bloom_knee: f32,
    pub bloom_intensity: f32,
    pub bloom_radius: f32,
    pub tonemap: bool,
    pub exposure: f32,
    pub grade: bool,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub saturation: f32,
    pub contrast: f32,
    pub view_mode: ViewMode,
}

impl PostSettings {
    /// Cool purple shadows and saturated color, aiming for the reference art
    pub fn star_birbs_grade(&mut self) {
        self.lift = [0.06, 0.0, 0.14];
        self.gamma = [1.0, 0.95, 1.05];
        self.gain = [1.05, 0.98, 1.08];
        self.saturation = 1.35;
        self.contrast = 1.1;
    }

    /// Back to no change
    pub fn reset_grade(&mut self) {
        let neutral = PostSettings::default();
        self.lift = neutral.lift;
        self.gamma = neutral.gamma;
        self.gain = neutral.gain;
        self.saturation = neutral.saturation;
        self.contrast = neutral.contrast;
    }
}

impl Default for PostSettings {
    fn default() -> Self {
        PostSettings {
            outline: false,
            outline_thickness: 1.0,
            depth_threshold: 0.1,
            normal_threshold: 0.5,
            outline_darken: 0.35,
            bloom: false,
            bloom_threshold: 1.0,
            bloom_knee: 0.5,
            bloom_intensity: 0.3,
            bloom_radius: 1.0,
            tonemap: false,
            exposure: 1.0,
            grade: false,
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
            saturation: 1.0,
            contrast: 1.0,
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
