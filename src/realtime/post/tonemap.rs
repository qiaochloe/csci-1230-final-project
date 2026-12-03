use super::PingPong;
use super::pass::Pass;

/// Reinhard tonemapping from HDR into display range
#[derive(Clone, Copy)]
pub struct TonemapSettings {
    pub enabled: bool,
    pub exposure: f32,
}

impl Default for TonemapSettings {
    fn default() -> Self {
        TonemapSettings {
            enabled: false,
            exposure: 1.0,
        }
    }
}

pub(super) struct Tonemap {
    pass: Pass,
}

impl Tonemap {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Tonemap {
            pass: Pass::new(gl, "tonemap"),
        }
    }

    pub(super) fn run(&self, gl: &glow::Context, chain: &mut PingPong, settings: &TonemapSettings) {
        chain.step(gl, &self.pass, |p| {
            p.set_f32(gl, "exposure", settings.exposure);
        });
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.pass.destroy(gl);
    }
}
