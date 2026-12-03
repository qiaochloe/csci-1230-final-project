mod bloom;
mod grade;
mod outline;
pub(crate) mod pass;
mod tonemap;

use glow::{HasContext, NativeFramebuffer, NativeTexture, VertexArray};

use super::targets::SceneTargets;
use crate::settings::{PostSettings, ViewMode};
use bloom::Bloom;
use grade::Grade;
use outline::Outline;
use pass::{Pass, UNIT_BLOOM, UNIT_DEPTH, UNIT_NORMAL, UNIT_PREV, alloc_texture, bind_texture};
use tonemap::Tonemap;

pub use bloom::BloomSettings;
pub use grade::GradeSettings;
pub use outline::OutlineSettings;
pub use tonemap::TonemapSettings;

/// Two full size textures that passes take turns reading and writing
struct PingPong {
    fbos: [NativeFramebuffer; 2],
    textures: [NativeTexture; 2],
    width: i32,
    height: i32,
    input: NativeTexture, // Result so far
    next: usize,          // Index of the texture the next pass writes
}

impl PingPong {
    fn new(gl: &glow::Context) -> Self {
        unsafe {
            let fbos = [
                gl.create_framebuffer().expect("failed to create FBO"),
                gl.create_framebuffer().expect("failed to create FBO"),
            ];
            let textures = [
                gl.create_texture().expect("failed to create texture"),
                gl.create_texture().expect("failed to create texture"),
            ];
            let mut chain = PingPong {
                fbos,
                textures,
                width: 0,
                height: 0,
                input: textures[0],
                next: 0,
            };
            chain.resize(gl, 1, 1);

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
                    eprintln!("Error: post framebuffer is not complete");
                }
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            chain
        }
    }

    fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) {
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        unsafe {
            for texture in self.textures {
                alloc_texture(
                    gl,
                    texture,
                    glow::RGBA16F,
                    glow::RGBA,
                    glow::FLOAT,
                    width,
                    height,
                    glow::NEAREST,
                );
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// Starts a new chain from `input`
    fn start(&mut self, input: NativeTexture) {
        self.input = input;
        self.next = 0;
    }

    /// Runs `pass` on the result so far and makes its output the new result
    fn step(&mut self, gl: &glow::Context, pass: &Pass, set: impl FnOnce(&Pass)) {
        let viewport = [0, 0, self.width, self.height];
        pass.draw(gl, Some(self.fbos[self.next]), viewport, self.input, set);
        self.input = self.textures[self.next];
        self.next = 1 - self.next;
    }

    fn texel_size(&self) -> [f32; 2] {
        [1.0 / self.width as f32, 1.0 / self.height as f32]
    }

    fn destroy(&self, gl: &glow::Context) {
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

/// Runs the enabled passes over the scene targets in a fixed order. The
/// composite pass always runs last and draws into the output framebuffer
pub struct PostPipeline {
    vao: VertexArray,
    chain: PingPong,
    outline: Outline,
    bloom: Bloom,
    tonemap: Tonemap,
    grade: Grade,
    composite: Pass,
}

impl PostPipeline {
    pub fn new(gl: &glow::Context) -> Self {
        PostPipeline {
            // Core profile needs a bound VAO to draw, even with no attributes
            vao: unsafe { gl.create_vertex_array().expect("failed to create VAO") },
            chain: PingPong::new(gl),
            outline: Outline::new(gl),
            bloom: Bloom::new(gl),
            tonemap: Tonemap::new(gl),
            grade: Grade::new(gl),
            composite: Pass::new(gl, "composite"),
        }
    }

    /// Runs every enabled pass, then composites into `output` at `viewport`
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        gl: &glow::Context,
        targets: &SceneTargets,
        output: Option<NativeFramebuffer>,
        viewport: [i32; 4],
        settings: &PostSettings,
        near: f32,
        far: f32,
    ) {
        self.chain.resize(gl, targets.width, targets.height);
        self.bloom.resize(gl, targets.width, targets.height);

        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vao));
            bind_texture(gl, UNIT_NORMAL, Some(targets.normal));
            bind_texture(gl, UNIT_DEPTH, Some(targets.depth));
        }

        // Bloom blurs the raw scene color
        let glow_texture = if settings.bloom.enabled || settings.view_mode == ViewMode::Bloom {
            self.bloom.blur(gl, targets.color, &settings.bloom)
        } else {
            None
        };
        // Composite declares the bloom sampler even when bloom is off. We'll
        // get a warning if its unit is empty, so bind the scene color as a stand-in
        unsafe { bind_texture(gl, UNIT_BLOOM, Some(glow_texture.unwrap_or(targets.color))) };

        self.chain.start(targets.color);

        // Added before tonemapping, while values can still exceed 1
        if settings.bloom.enabled && glow_texture.is_some() {
            self.bloom.combine(gl, &mut self.chain, &settings.bloom);
        }

        if settings.tonemap.enabled {
            self.tonemap.run(gl, &mut self.chain, &settings.tonemap);
        }

        // Separate from tonemapping so grading always sees display values
        if settings.tonemap.gamma {
            self.tonemap.gamma(gl, &mut self.chain);
        }

        // After tonemapping, so darken is the same on bright and dim surfaces.
        // Edges view needs the mask even when outlines are off
        if settings.outline.enabled || settings.view_mode == ViewMode::Edges {
            self.outline
                .run(gl, &mut self.chain, &settings.outline, near, far);
        }

        // Grading runs after tonemapping, on display values
        if settings.grade.enabled {
            self.grade.run(gl, &mut self.chain, &settings.grade);
        }

        // Composite into the output
        self.composite
            .draw(gl, output, viewport, self.chain.input, |p| {
                p.set_i32(gl, "view_mode", settings.view_mode as i32);
                p.set_f32(gl, "near", near);
                p.set_f32(gl, "far", far);
            });

        unsafe {
            gl.bind_vertex_array(None);
            gl.use_program(None);
            for unit in [UNIT_PREV, UNIT_NORMAL, UNIT_DEPTH, UNIT_BLOOM] {
                bind_texture(gl, unit, None);
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    pub fn destroy(mut self, gl: &glow::Context) {
        self.chain.destroy(gl);
        self.outline.destroy(gl);
        self.bloom.destroy(gl);
        self.tonemap.destroy(gl);
        self.grade.destroy(gl);
        self.composite.destroy(gl);
        unsafe { gl.delete_vertex_array(self.vao) };
    }
}
