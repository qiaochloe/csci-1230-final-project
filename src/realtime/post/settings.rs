/// Sobel edges on depth and normals, drawn as a darker shade of the surface
#[derive(Clone, Copy)]
pub struct OutlineSettings {
    pub enabled: bool,
    pub thickness: f32,
    pub depth_threshold: f32,
    pub normal_threshold: f32,
    pub darken: f32,
}

impl Default for OutlineSettings {
    fn default() -> Self {
        OutlineSettings {
            enabled: false,
            thickness: 1.0,
            depth_threshold: 0.1,
            normal_threshold: 1.0,
            darken: 0.35,
        }
    }
}

/// Glow around pixels brighter than the threshold
#[derive(Clone, Copy)]
pub struct BloomSettings {
    pub enabled: bool,
    pub threshold: f32,
    pub intensity: f32,
}

impl Default for BloomSettings {
    fn default() -> Self {
        BloomSettings {
            enabled: false,
            threshold: 1.0,
            intensity: 0.3,
        }
    }
}

/// Reinhard tonemapping from HDR into display range, then display gamma
#[derive(Clone, Copy)]
pub struct TonemapSettings {
    pub enabled: bool,
    pub exposure: f32,
    pub gamma: bool,
}

impl Default for TonemapSettings {
    fn default() -> Self {
        TonemapSettings {
            enabled: false,
            exposure: 1.0,
            gamma: false,
        }
    }
}

/// Lift, gamma, and gain per channel, then contrast and saturation
#[derive(Clone, Copy)]
pub struct GradeSettings {
    pub enabled: bool,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub saturation: f32,
    pub contrast: f32,
}

impl Default for GradeSettings {
    // Every default leaves the image unchanged
    fn default() -> Self {
        GradeSettings {
            enabled: false,
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
            saturation: 1.0,
            contrast: 1.0,
        }
    }
}

impl GradeSettings {
    /// Cool purple shadows and saturated color
    pub fn star_birbs(&mut self) {
        self.lift = [0.06, 0.0, 0.14];
        self.gamma = [1.0, 0.95, 1.05];
        self.gain = [1.05, 0.98, 1.08];
        self.saturation = 1.35;
        self.contrast = 1.1;
    }

    /// Back to no change
    pub fn reset(&mut self) {
        *self = GradeSettings {
            enabled: self.enabled,
            ..Default::default()
        };
    }
}
