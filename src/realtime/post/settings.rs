/// Sobel edges on normals, drawn as a lighter lip on creases
#[derive(Clone, Copy)]
pub struct OutlineSettings {
    pub enabled: bool,
    pub thickness: f32,
    pub normal_threshold: f32,
    /// How far a crease moves toward white, from 0 for none to 1 for white
    pub lighten: f32,
}

impl Default for OutlineSettings {
    fn default() -> Self {
        OutlineSettings {
            enabled: true,
            thickness: 1.0,
            normal_threshold: 1.4,
            lighten: 0.35,
        }
    }
}

/// Scattered stars drawn where the background shows
#[derive(Clone, Copy)]
pub struct StarSettings {
    pub enabled: bool,
    /// Fraction of grid cells that hold a star
    pub density: f32,
}

impl Default for StarSettings {
    fn default() -> Self {
        StarSettings {
            enabled: true,
            density: 0.35,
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
            enabled: true,
            threshold: 1.5,
            intensity: 0.4,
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
            enabled: true,
            exposure: 1.3,
            gamma: true,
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
    /// How much the corners darken, from 0 for none to 1 for black
    pub vignette: f32,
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
            vignette: 0.0,
        }
    }
}

impl GradeSettings {
    /// Cool purple shadows and saturated color
    pub fn star_birbs(&mut self) {
        self.lift = [0.06, 0.0, 0.14];
        self.gamma = [1.0, 0.95, 1.05];
        self.gain = [1.05, 0.98, 1.08];
        self.saturation = 1.15;
        self.contrast = 1.15;
        self.vignette = 0.5;
    }

    /// Back to no change
    pub fn reset(&mut self) {
        *self = GradeSettings {
            enabled: self.enabled,
            ..Default::default()
        };
    }
}
