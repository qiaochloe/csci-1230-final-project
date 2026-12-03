use super::PingPong;
use super::pass::Pass;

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

pub(super) struct Grade {
    pass: Pass,
}

impl Grade {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Grade {
            pass: Pass::new(gl, "grade"),
        }
    }

    pub(super) fn run(&self, gl: &glow::Context, chain: &mut PingPong, settings: &GradeSettings) {
        chain.step(gl, &self.pass, |p| {
            p.set_vec3(gl, "lift", settings.lift);
            p.set_vec3(gl, "gamma", settings.gamma);
            p.set_vec3(gl, "gain", settings.gain);
            p.set_f32(gl, "saturation", settings.saturation);
            p.set_f32(gl, "contrast", settings.contrast);
        });
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.pass.destroy(gl);
    }
}
