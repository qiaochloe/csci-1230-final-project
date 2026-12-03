use glow::{HasContext, NativeFramebuffer, NativeTexture};

use super::pass::{Pass, alloc_texture};
use super::settings::BloomSettings;

/// Each round blurs once horizontally and once vertically
const BLUR_ROUNDS: usize = 5;

/// Blurs the bright parts of the scene at half resolution.
/// Two textures take turns being read and written, so each
/// blur step reads the result of the step before it
pub(super) struct Bloom {
    blur: Pass,
    fbos: [NativeFramebuffer; 2],
    textures: [NativeTexture; 2],
    width: i32, // Half of the scene size
    height: i32,
}

impl Bloom {
    pub(super) fn new(gl: &glow::Context) -> Self {
        unsafe {
            let fbos = [
                gl.create_framebuffer().expect("failed to create FBO"),
                gl.create_framebuffer().expect("failed to create FBO"),
            ];
            let textures = [
                gl.create_texture().expect("failed to create texture"),
                gl.create_texture().expect("failed to create texture"),
            ];
            let mut bloom = Bloom {
                blur: Pass::new(gl, "bloom"),
                fbos,
                textures,
                width: 0,
                height: 0,
            };
            // Storage must exist before attaching. The real size comes on the first frame
            bloom.resize(gl, 2, 2);

            for (fbo, texture) in fbos.iter().zip(textures) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(*fbo));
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
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            bloom
        }
    }

    /// Reallocates both textures at half of the scene size
    pub(super) fn resize(&mut self, gl: &glow::Context, scene_width: i32, scene_height: i32) {
        let width = (scene_width / 2).max(1);
        let height = (scene_height / 2).max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        unsafe {
            for texture in self.textures {
                // Linear filtering smooths the glow when it is stretched
                // back up to full size in the final pass
                alloc_texture(
                    gl,
                    texture,
                    glow::RGBA16F,
                    glow::RGBA,
                    glow::FLOAT,
                    width,
                    height,
                    glow::LINEAR,
                );
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// Blurs the bright parts of `scene` and returns the texture holding the
    /// glow. Expects the fullscreen VAO to be bound already
    pub(super) fn run(
        &self,
        gl: &glow::Context,
        scene: NativeTexture,
        settings: &BloomSettings,
    ) -> NativeTexture {
        let viewport = [0, 0, self.width, self.height];
        let texel = [1.0 / self.width as f32, 1.0 / self.height as f32];

        let mut source = scene;
        for step in 0..BLUR_ROUNDS * 2 {
            // Even steps blur horizontally into texture 0, odd steps blur
            // vertically into texture 1
            let target = step % 2;
            let direction = if target == 0 {
                [texel[0], 0.0]
            } else {
                [0.0, texel[1]]
            };

            self.blur
                .draw(gl, Some(self.fbos[target]), viewport, source, |p| {
                    p.set_vec2(gl, "direction", direction);
                    // Only the first step reads the scene, so only it
                    // throws away the parts that are not bright
                    p.set_i32(gl, "keep_bright", (step == 0) as i32);
                    p.set_f32(gl, "threshold", settings.threshold);
                });
            source = self.textures[target];
        }
        source
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        self.blur.destroy(gl);
        unsafe {
            for fbo in self.fbos {
                gl.delete_framebuffer(fbo);
            }
            for texture in self.textures {
                gl.delete_texture(texture);
            }
        }
    }
}
