use glow::{HasContext, NativeFramebuffer, NativeTexture};

pub struct SceneTargets {
    pub fbo: NativeFramebuffer,
    pub color: NativeTexture,  // HDR
    pub normal: NativeTexture, // in view space
    pub depth: NativeTexture,  // sampled from texture
    pub width: i32,
    pub height: i32,
}

impl SceneTargets {
    pub fn new(gl: &glow::Context, width: i32, height: i32) -> Self {
        unsafe {
            let fbo = gl.create_framebuffer().expect("failed to create FBO");
            let color = gl.create_texture().expect("failed to create texture");
            let normal = gl.create_texture().expect("failed to create texture");
            let depth = gl.create_texture().expect("failed to create texture");

            let mut targets = SceneTargets {
                fbo,
                color,
                normal,
                depth,
                width: 0,
                height: 0,
            };
            targets.resize(gl, width, height);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(color),
                0,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT1,
                glow::TEXTURE_2D,
                Some(normal),
                0,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::TEXTURE_2D,
                Some(depth),
                0,
            );
            gl.draw_buffers(&[glow::COLOR_ATTACHMENT0, glow::COLOR_ATTACHMENT1]);

            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                eprintln!("Error: scene framebuffer is not complete");
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);

            targets
        }
    }

    /// Reallocates storage when the size changes
    pub fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;

        unsafe {
            Self::alloc(
                gl,
                self.color,
                glow::RGBA16F,
                glow::RGBA,
                glow::FLOAT,
                width,
                height,
            );
            Self::alloc(
                gl,
                self.normal,
                glow::RGBA16F,
                glow::RGBA,
                glow::FLOAT,
                width,
                height,
            );
            Self::alloc(
                gl,
                self.depth,
                glow::DEPTH_COMPONENT24,
                glow::DEPTH_COMPONENT,
                glow::UNSIGNED_INT,
                width,
                height,
            );
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    pub(super) unsafe fn alloc(
        gl: &glow::Context,
        texture: NativeTexture,
        internal: u32,
        format: u32,
        ty: u32,
        width: i32,
        height: i32,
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
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::NEAREST as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::NEAREST as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_EDGE as i32,
            );
        }
    }

    /// Binds the FBO, sets the viewport to cover it, and clears every attachment
    pub fn bind_and_clear(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, self.width, self.height);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.color);
            gl.delete_texture(self.normal);
            gl.delete_texture(self.depth);
            gl.delete_framebuffer(self.fbo);
        }
    }
}
