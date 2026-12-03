use glow::{HasContext, NativeFramebuffer, NativeTexture};

use super::PingPong;
use super::pass::{Pass, alloc_texture};

const MAX_LEVELS: usize = 6;

/// Glow around pixels brighter than the threshold
#[derive(Clone, Copy)]
pub struct BloomSettings {
    pub enabled: bool,
    pub threshold: f32,
    pub knee: f32,
    pub intensity: f32,
    pub radius: f32,
}

impl Default for BloomSettings {
    fn default() -> Self {
        BloomSettings {
            enabled: false,
            threshold: 1.0,
            knee: 0.5,
            intensity: 0.3,
            radius: 1.0,
        }
    }
}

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
    combine: Pass,
    levels: Vec<Level>,
    width: i32,
    height: i32,
}

impl Bloom {
    pub(super) fn new(gl: &glow::Context) -> Self {
        Bloom {
            down: Pass::new(gl, "bloom_down"),
            up: Pass::new(gl, "bloom_up"),
            combine: Pass::new(gl, "bloom_combine"),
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
                // Smooth sampling between texels is what makes the blur cheap
                alloc_texture(
                    gl,
                    texture,
                    glow::RGBA16F,
                    glow::RGBA,
                    glow::FLOAT,
                    w,
                    h,
                    glow::LINEAR,
                );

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

    /// Blurs the bright parts of `source` and returns the largest level,
    /// which holds the glow. Expects the fullscreen VAO to be bound already
    pub(super) fn blur(
        &self,
        gl: &glow::Context,
        source: NativeTexture,
        settings: &BloomSettings,
    ) -> Option<NativeTexture> {
        let first = self.levels.first()?;

        // Shrink, keeping only the bright parts on the first step
        let mut src = (source, self.width, self.height);
        for (i, level) in self.levels.iter().enumerate() {
            Self::draw(gl, &self.down, level, src, |p| {
                p.set_i32(gl, "prefilter", (i == 0) as i32);
                p.set_f32(gl, "threshold", settings.threshold);
                p.set_f32(gl, "knee", settings.knee);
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
            Self::draw(gl, &self.up, large, src, |p| {
                p.set_f32(gl, "radius", settings.radius);
            });
        }
        unsafe { gl.disable(glow::BLEND) };

        Some(first.texture)
    }

    /// Adds the glow from `blur` onto the chain. Expects it bound to the bloom unit
    pub(super) fn combine(
        &self,
        gl: &glow::Context,
        chain: &mut PingPong,
        settings: &BloomSettings,
    ) {
        chain.step(gl, &self.combine, |p| {
            p.set_f32(gl, "intensity", settings.intensity);
        });
    }

    /// Draws `pass` into `target`, reading from `src`
    fn draw(
        gl: &glow::Context,
        pass: &Pass,
        target: &Level,
        src: (NativeTexture, i32, i32),
        set: impl FnOnce(&Pass),
    ) {
        let (texture, sw, sh) = src;
        let viewport = [0, 0, target.width, target.height];
        pass.draw(gl, Some(target.fbo), viewport, texture, |p| {
            p.set_vec2(gl, "src_texel", [1.0 / sw as f32, 1.0 / sh as f32]);
            set(p);
        });
    }

    fn destroy_levels(&mut self, gl: &glow::Context) {
        for level in self.levels.drain(..) {
            unsafe {
                gl.delete_framebuffer(level.fbo);
                gl.delete_texture(level.texture);
            }
        }
    }

    pub(super) fn destroy(&mut self, gl: &glow::Context) {
        self.down.destroy(gl);
        self.up.destroy(gl);
        self.combine.destroy(gl);
        self.destroy_levels(gl);
    }
}
