use glow::{HasContext, NativeFramebuffer, NativeTexture};

use super::post::{Pass, UNIT_PREV};
use super::targets::SceneTargets;
use crate::settings::PostSettings;

const MAX_LEVELS: usize = 6;

/// One step of the blur chain, half the size of the one before
struct Level {
    fbo: NativeFramebuffer,
    texture: NativeTexture,
    width: i32,
    height: i32,
}

/// Blurs the bright parts of the scene by shrinking them down a chain of
/// smaller textures, then growing them back up and adding each step together
pub(super) struct Bloom {
    down: Pass,
    up: Pass,
    levels: Vec<Level>,
    width: i32,
    height: i32,
}

impl Bloom {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Bloom {
            down: Pass::new(gl, "resources/shaders/post/bloom_down.frag"),
            up: Pass::new(gl, "resources/shaders/post/bloom_up.frag"),
            levels: Vec::new(),
            width: 0,
            height: 0,
        }
    }

    /// Rebuilds the chain for a new scene size
    pub(super) fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) {
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        self.destroy_levels(gl);

        let (mut w, mut h) = (width / 2, height / 2);
        while self.levels.len() < MAX_LEVELS && w >= 2 && h >= 2 {
            unsafe {
                let fbo = gl.create_framebuffer().expect("failed to create FBO");
                let texture = gl.create_texture().expect("failed to create texture");
                SceneTargets::alloc(gl, texture, glow::RGBA16F, glow::RGBA, glow::FLOAT, w, h);

                // Smooth sampling between texels is what makes the blur cheap
                for param in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, param, glow::LINEAR as i32);
                }

                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(texture),
                    0,
                );
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    eprintln!("Error: bloom framebuffer is not complete");
                }

                self.levels.push(Level {
                    fbo,
                    texture,
                    width: w,
                    height: h,
                });
            }
            w /= 2;
            h /= 2;
        }

        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
    }

    /// Blurs `source` and returns the largest level, which holds the result.
    /// Expects the fullscreen VAO to be bound already
    pub(super) fn run(
        &self,
        gl: &glow::Context,
        source: NativeTexture,
        settings: &PostSettings,
        near: f32,
        far: f32,
    ) -> Option<NativeTexture> {
        let first = self.levels.first()?;

        // Shrink, keeping only the bright parts on the first step
        let mut src = (source, self.width, self.height);
        for (i, level) in self.levels.iter().enumerate() {
            self.draw(gl, &self.down, level, src, near, far, |p| {
                p.set_i32(gl, "prefilter", (i == 0) as i32);
                p.set_f32(gl, "threshold", settings.bloom_threshold);
                p.set_f32(gl, "knee", settings.bloom_knee);
            });
            src = (level.texture, level.width, level.height);
        }

        // Grow back up, adding each smaller level onto the next larger one
        unsafe {
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
        }
        for pair in self.levels.windows(2).rev() {
            let (large, small) = (&pair[0], &pair[1]);
            let src = (small.texture, small.width, small.height);
            self.draw(gl, &self.up, large, src, near, far, |p| {
                p.set_f32(gl, "radius", settings.bloom_radius);
            });
        }
        unsafe { gl.disable(glow::BLEND) };

        Some(first.texture)
    }

    /// Draws `pass` into `target`, reading from `src`
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &self,
        gl: &glow::Context,
        pass: &Pass,
        target: &Level,
        src: (NativeTexture, i32, i32),
        near: f32,
        far: f32,
        set: impl Fn(&Pass),
    ) {
        let (texture, sw, sh) = src;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target.fbo));
            gl.viewport(0, 0, target.width, target.height);
            gl.active_texture(glow::TEXTURE0 + UNIT_PREV);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            pass.begin(gl, target.width, target.height, near, far);
            pass.set_vec2(gl, "src_texel", [1.0 / sw as f32, 1.0 / sh as f32]);
            set(pass);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    fn destroy_levels(&mut self, gl: &glow::Context) {
        for level in self.levels.drain(..) {
            unsafe {
                gl.delete_framebuffer(level.fbo);
                gl.delete_texture(level.texture);
            }
        }
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.down.destroy(gl);
        self.up.destroy(gl);
        for level in &self.levels {
            unsafe {
                gl.delete_framebuffer(level.fbo);
                gl.delete_texture(level.texture);
            }
        }
    }
}
