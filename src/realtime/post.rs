use glow::{HasContext, NativeFramebuffer, NativeTexture, Program, VertexArray};

use super::targets::SceneTargets;
use crate::settings::PostSettings;
use crate::utils::shaderloader::ShaderLoader;

const FULLSCREEN_VERT: &str = "resources/shaders/post/fullscreen.vert";

// Texture units every pass samples from
const UNIT_COLOR: u32 = 0;
const UNIT_NORMAL: u32 = 1;
const UNIT_DEPTH: u32 = 2;
const UNIT_PREV: u32 = 3;

/// One fullscreen shader in the chain
struct Pass {
    program: Program,
}

impl Pass {
    fn new(gl: &glow::Context, frag_path: &str) -> Self {
        let program = ShaderLoader::create_shader_program(gl, FULLSCREEN_VERT, frag_path)
            .unwrap_or_else(|e| panic!("failed to build {frag_path}: {e}"));
        Pass { program }
    }

    /// Binds the program and the inputs shared by every pass
    fn begin(&self, gl: &glow::Context, width: i32, height: i32, near: f32, far: f32) {
        unsafe {
            gl.use_program(Some(self.program));
            self.set_i32(gl, "scene_color", UNIT_COLOR as i32);
            self.set_i32(gl, "scene_normal", UNIT_NORMAL as i32);
            self.set_i32(gl, "scene_depth", UNIT_DEPTH as i32);
            self.set_i32(gl, "prev", UNIT_PREV as i32);
            let loc = gl.get_uniform_location(self.program, "texel_size");
            gl.uniform_2_f32(loc.as_ref(), 1.0 / width as f32, 1.0 / height as f32);
        }
        self.set_f32(gl, "near", near);
        self.set_f32(gl, "far", far);
    }

    // Uniforms are looked up by name each frame. There are only a handful per
    // pass, so caching is not worth the bookkeeping
    fn set_f32(&self, gl: &glow::Context, name: &str, value: f32) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_1_f32(loc.as_ref(), value);
        }
    }

    fn set_vec3(&self, gl: &glow::Context, name: &str, value: [f32; 3]) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_3_f32_slice(loc.as_ref(), &value);
        }
    }

    fn set_i32(&self, gl: &glow::Context, name: &str, value: i32) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_1_i32(loc.as_ref(), value);
        }
    }

    fn destroy(&self, gl: &glow::Context) {
        unsafe { gl.delete_program(self.program) };
    }
}

/// Runs fullscreen passes over the scene targets. Each enabled pass reads the
/// previous result and writes into one of two ping-pong textures. The
/// composite pass always runs last and draws into the output framebuffer.
pub struct PostPipeline {
    vao: VertexArray,
    fbos: [NativeFramebuffer; 2],
    textures: [NativeTexture; 2],
    width: i32,
    height: i32,

    outline: Pass,
    tonemap: Pass,
    grade: Pass,
    composite: Pass,
}

impl PostPipeline {
    pub fn new(gl: &glow::Context) -> Self {
        unsafe {
            // Core profile needs a bound VAO to draw, even with no attributes
            let vao = gl.create_vertex_array().expect("failed to create VAO");
            let fbos = [
                gl.create_framebuffer().expect("failed to create FBO"),
                gl.create_framebuffer().expect("failed to create FBO"),
            ];
            let textures = [
                gl.create_texture().expect("failed to create texture"),
                gl.create_texture().expect("failed to create texture"),
            ];

            let mut pipeline = PostPipeline {
                vao,
                fbos,
                textures,
                width: 0,
                height: 0,
                outline: Pass::new(gl, "resources/shaders/post/outline.frag"),
                tonemap: Pass::new(gl, "resources/shaders/post/tonemap.frag"),
                grade: Pass::new(gl, "resources/shaders/post/grade.frag"),
                composite: Pass::new(gl, "resources/shaders/post/composite.frag"),
            };
            pipeline.resize(gl, 1, 1);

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

            pipeline
        }
    }

    pub fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) {
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        unsafe {
            for texture in self.textures {
                SceneTargets::alloc(
                    gl,
                    texture,
                    glow::RGBA16F,
                    glow::RGBA,
                    glow::FLOAT,
                    width,
                    height,
                );
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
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
        self.resize(gl, targets.width, targets.height);
        let (w, h) = (targets.width, targets.height);

        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vao));

            Self::bind_texture(gl, UNIT_COLOR, targets.color);
            Self::bind_texture(gl, UNIT_NORMAL, targets.normal);
            Self::bind_texture(gl, UNIT_DEPTH, targets.depth);
        }

        let mut input = targets.color;
        let mut next = 0;

        // Draws one intermediate pass and makes its result the next input
        let mut step = |gl: &glow::Context, pass: &Pass, set: &dyn Fn(&Pass)| unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbos[next]));
            gl.viewport(0, 0, w, h);
            Self::bind_texture(gl, UNIT_PREV, input);
            pass.begin(gl, w, h, near, far);
            set(pass);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            input = self.textures[next];
            next = 1 - next;
        };

        if settings.outline {
            step(gl, &self.outline, &|p| {
                p.set_f32(gl, "thickness", settings.outline_thickness);
                p.set_f32(gl, "depth_threshold", settings.depth_threshold);
                p.set_f32(gl, "normal_threshold", settings.normal_threshold);
                p.set_f32(gl, "darken", settings.outline_darken);
            });
        }

        if settings.tonemap {
            step(gl, &self.tonemap, &|p| {
                p.set_f32(gl, "exposure", settings.exposure)
            });
        }

        // Grading runs after tonemapping, on display values
        if settings.grade {
            step(gl, &self.grade, &|p| {
                p.set_vec3(gl, "lift", settings.lift);
                p.set_vec3(gl, "gamma", settings.gamma);
                p.set_vec3(gl, "gain", settings.gain);
                p.set_f32(gl, "saturation", settings.saturation);
                p.set_f32(gl, "contrast", settings.contrast);
            });
        }

        // Composite into the output
        unsafe {
            let [x, y, vw, vh] = viewport;
            gl.bind_framebuffer(glow::FRAMEBUFFER, output);
            gl.viewport(x, y, vw, vh);
            Self::bind_texture(gl, UNIT_PREV, input);
            self.composite.begin(gl, w, h, near, far);
            self.composite
                .set_i32(gl, "view_mode", settings.view_mode as i32);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            gl.bind_vertex_array(None);
            gl.use_program(None);
            for unit in [UNIT_COLOR, UNIT_NORMAL, UNIT_DEPTH, UNIT_PREV] {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    unsafe fn bind_texture(gl: &glow::Context, unit: u32, texture: NativeTexture) {
        unsafe {
            gl.active_texture(glow::TEXTURE0 + unit);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        self.outline.destroy(gl);
        self.tonemap.destroy(gl);
        self.grade.destroy(gl);
        self.composite.destroy(gl);
        unsafe {
            gl.delete_vertex_array(self.vao);
            for fbo in self.fbos {
                gl.delete_framebuffer(fbo);
            }
            for texture in self.textures {
                gl.delete_texture(texture);
            }
        }
    }
}
