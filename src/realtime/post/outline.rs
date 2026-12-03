use super::PingPong;
use super::pass::Pass;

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

pub(super) struct Outline {
    pass: Pass,
}

impl Outline {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Outline {
            pass: Pass::new(gl, "outline"),
        }
    }

    pub(super) fn run(
        &self,
        gl: &glow::Context,
        chain: &mut PingPong,
        settings: &OutlineSettings,
        near: f32,
        far: f32,
    ) {
        let texel_size = chain.texel_size();
        chain.step(gl, &self.pass, |p| {
            p.set_vec2(gl, "texel_size", texel_size);
            p.set_f32(gl, "near", near);
            p.set_f32(gl, "far", far);
            p.set_f32(gl, "thickness", settings.thickness);
            p.set_f32(gl, "depth_threshold", settings.depth_threshold);
            p.set_f32(gl, "normal_threshold", settings.normal_threshold);
            p.set_f32(gl, "darken", settings.darken);
        });
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.pass.destroy(gl);
    }
}
