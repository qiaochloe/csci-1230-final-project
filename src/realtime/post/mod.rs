mod bloom;
pub(crate) mod pass;
mod settings;

use glow::{HasContext, NativeFramebuffer, NativeTexture, VertexArray};

use super::targets::SceneTargets;
use crate::settings::{PostSettings, ViewMode};
use bloom::Bloom;
use pass::{Pass, UNIT_BLOOM, UNIT_DEPTH, UNIT_NORMAL, UNIT_SHADOW, UNIT_SOURCE, bind_texture};

pub use settings::{BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings};

/// Turns the offscreen scene targets into the image on screen in two stages.
///
/// 1. Bloom blurs the bright parts of the scene into its own small textures
/// 2. The final pass reads the scene and the glow, then applies bloom,
///    tonemapping, gamma, outlines, and color grading in one shader and
///    draws into the output framebuffer
pub struct PostPipeline {
    vao: VertexArray,
    bloom: Bloom,
    final_pass: Pass,
}

impl PostPipeline {
    pub fn new(gl: &glow::Context) -> Self {
        PostPipeline {
            // Core profile needs a bound VAO to draw, even with no attributes
            vao: unsafe { gl.create_vertex_array().expect("failed to create VAO") },
            bloom: Bloom::new(gl),
            final_pass: Pass::new(gl, "final"),
        }
    }

    /// Runs bloom if needed, then the final pass into `output` at `viewport`.
    /// `shadow_map` is only read by the shadow map debug view
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        gl: &glow::Context,
        targets: &SceneTargets,
        shadow_map: Option<NativeTexture>,
        output: Option<NativeFramebuffer>,
        viewport: [i32; 4],
        settings: &PostSettings,
        near: f32,
        far: f32,
    ) {
        self.bloom.resize(gl, targets.width, targets.height);

        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vao));
        }

        // The Bloom view needs the glow even when bloom is off.
        let need_glow = settings.bloom.enabled || settings.view_mode == ViewMode::Bloom;
        let glow_texture = if need_glow {
            self.bloom.run(gl, targets.color, &settings.bloom)
        } else {
            targets.color
        };

        // The source texture is bound by `draw`, the rest here
        unsafe {
            bind_texture(gl, UNIT_NORMAL, Some(targets.normal));
            bind_texture(gl, UNIT_DEPTH, Some(targets.depth));
            bind_texture(gl, UNIT_BLOOM, Some(glow_texture));
            bind_texture(gl, UNIT_SHADOW, shadow_map);
        }
        let texel_size = [1.0 / targets.width as f32, 1.0 / targets.height as f32];
        let (outline, bloom, tonemap, grade) = (
            &settings.outline,
            &settings.bloom,
            &settings.tonemap,
            &settings.grade,
        );
        self.final_pass
            .draw(gl, output, viewport, targets.color, |p| {
                p.set_f32(gl, "near", near);
                p.set_f32(gl, "far", far);

                p.set_i32(gl, "bloom_enabled", bloom.enabled as i32);
                p.set_f32(gl, "bloom_intensity", bloom.intensity);

                p.set_i32(gl, "tonemap_enabled", tonemap.enabled as i32);
                p.set_f32(gl, "exposure", tonemap.exposure);
                p.set_i32(gl, "gamma_enabled", tonemap.gamma as i32);

                p.set_i32(gl, "outline_enabled", outline.enabled as i32);
                p.set_vec2(gl, "texel_size", texel_size);
                p.set_f32(gl, "thickness", outline.thickness);
                p.set_f32(gl, "normal_threshold", outline.normal_threshold);
                p.set_f32(gl, "lighten", outline.lighten);

                p.set_i32(gl, "stars_enabled", settings.stars.enabled as i32);
                p.set_f32(gl, "star_density", settings.stars.density);

                p.set_i32(gl, "grade_enabled", grade.enabled as i32);
                p.set_vec3(gl, "lift", grade.lift);
                p.set_vec3(gl, "gamma", grade.gamma);
                p.set_vec3(gl, "gain", grade.gain);
                p.set_f32(gl, "saturation", grade.saturation);
                p.set_f32(gl, "contrast", grade.contrast);
                p.set_f32(gl, "vignette", grade.vignette);

                p.set_i32(gl, "view_mode", settings.view_mode as i32);
            });

        // Leave GL state clean for egui
        unsafe {
            gl.bind_vertex_array(None);
            gl.use_program(None);
            for unit in [
                UNIT_SOURCE,
                UNIT_NORMAL,
                UNIT_DEPTH,
                UNIT_BLOOM,
                UNIT_SHADOW,
            ] {
                bind_texture(gl, unit, None);
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    pub fn destroy(self, gl: &glow::Context) {
        self.bloom.destroy(gl);
        self.final_pass.destroy(gl);
        unsafe { gl.delete_vertex_array(self.vao) };
    }
}
