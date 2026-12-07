use glow::{HasContext, NativeFramebuffer, NativeTexture, Program};

use crate::utils::shaderloader::ShaderLoader;

const FULLSCREEN_VERT: &str = "resources/shaders/post/fullscreen.vert";

// Texture units are fixed, so each pass sets its samplers once
pub(super) const UNIT_SOURCE: u32 = 0; // Input image of the pass
pub(super) const UNIT_NORMAL: u32 = 1;
pub(super) const UNIT_DEPTH: u32 = 2;
pub(super) const UNIT_BLOOM: u32 = 3;
pub(super) const UNIT_SHADOW: u32 = 4;

/// One fullscreen shader
pub(super) struct Pass {
    program: Program,
}

impl Pass {
    /// Loads `resources/shaders/post/{name}.frag`
    pub(super) fn new(gl: &glow::Context, name: &str) -> Self {
        let frag_path = format!("resources/shaders/post/{name}.frag");
        let program = ShaderLoader::create_shader_program(gl, FULLSCREEN_VERT, &frag_path)
            .unwrap_or_else(|e| panic!("failed to build {frag_path}: {e}"));
        let pass = Pass { program };

        unsafe { gl.use_program(Some(program)) };
        pass.set_i32(gl, "source", UNIT_SOURCE as i32);
        pass.set_i32(gl, "scene_normal", UNIT_NORMAL as i32);
        pass.set_i32(gl, "scene_depth", UNIT_DEPTH as i32);
        pass.set_i32(gl, "bloom", UNIT_BLOOM as i32);
        pass.set_i32(gl, "shadow_map", UNIT_SHADOW as i32);
        unsafe { gl.use_program(None) };

        pass
    }

    /// Draws into `target` at `viewport` with `input` as `source`.
    /// `set` fills in the uniforms specific to this pass
    pub(super) fn draw(
        &self,
        gl: &glow::Context,
        target: Option<NativeFramebuffer>,
        viewport: [i32; 4],
        input: NativeTexture,
        set: impl FnOnce(&Pass),
    ) {
        let [x, y, w, h] = viewport;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, target);
            gl.viewport(x, y, w, h);
            bind_texture(gl, UNIT_SOURCE, Some(input));
            gl.use_program(Some(self.program));
        }
        set(self);
        unsafe { gl.draw_arrays(glow::TRIANGLES, 0, 3) };
    }

    // Uniforms are looked up by name each frame. There are only a handful per
    // pass, so caching is not worth the bookkeeping
    pub(super) fn set_f32(&self, gl: &glow::Context, name: &str, value: f32) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_1_f32(loc.as_ref(), value);
        }
    }

    pub(super) fn set_vec2(&self, gl: &glow::Context, name: &str, value: [f32; 2]) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_2_f32_slice(loc.as_ref(), &value);
        }
    }

    pub(super) fn set_vec3(&self, gl: &glow::Context, name: &str, value: [f32; 3]) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_3_f32_slice(loc.as_ref(), &value);
        }
    }

    pub(super) fn set_i32(&self, gl: &glow::Context, name: &str, value: i32) {
        unsafe {
            let loc = gl.get_uniform_location(self.program, name);
            gl.uniform_1_i32(loc.as_ref(), value);
        }
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        unsafe { gl.delete_program(self.program) };
    }
}

pub(super) unsafe fn bind_texture(gl: &glow::Context, unit: u32, texture: Option<NativeTexture>) {
    unsafe {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, texture);
    }
}

/// Gives `texture` new storage of the given size, clamped at the edges
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn alloc_texture(
    gl: &glow::Context,
    texture: NativeTexture,
    internal: u32,
    format: u32,
    ty: u32,
    width: i32,
    height: i32,
    filter: u32,
) {
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            internal as i32,
            width,
            height,
            0,
            format,
            ty,
            None,
        );
        for (param, value) in [
            (glow::TEXTURE_MIN_FILTER, filter),
            (glow::TEXTURE_MAG_FILTER, filter),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
        }
    }
}
