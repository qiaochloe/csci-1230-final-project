use super::PingPong;
use super::pass::Pass;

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

pub(super) struct Tonemap {
    pass: Pass,
    gamma: Pass,
}

impl Tonemap {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Tonemap {
            pass: Pass::new(gl, "tonemap"),
            gamma: Pass::new(gl, "gamma"),
        }
    }

    pub(super) fn run(&self, gl: &glow::Context, chain: &mut PingPong, settings: &TonemapSettings) {
        chain.step(gl, &self.pass, |p| {
            p.set_f32(gl, "exposure", settings.exposure);
        });
    }

    /// Encodes linear values with gamma 2.2 for display
    pub(super) fn gamma(&self, gl: &glow::Context, chain: &mut PingPong) {
        chain.step(gl, &self.gamma, |_| {});
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.pass.destroy(gl);
        self.gamma.destroy(gl);
    }
}
