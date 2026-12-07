use glam::{Mat4, Vec3};
use glow::{HasContext, NativeFramebuffer, NativeTexture};

/// Depth from the sun, rendered into a square texture.
///
/// The scene is bounded, so the light's orthographic frustum is fitted to
/// a bounding sphere instead of the camera. That keeps shadows stable as
/// the camera moves, with no shimmering.
pub(super) struct ShadowMap {
    fbo: NativeFramebuffer,
    depth: NativeTexture,
    resolution: i32,
    light_space: Mat4,
}

impl ShadowMap {
    pub(super) fn new(gl: &glow::Context, resolution: i32) -> Self {
        unsafe {
            let fbo = gl.create_framebuffer().expect("failed to create FBO");
            let depth = gl.create_texture().expect("failed to create texture");
            let mut map = ShadowMap {
                fbo,
                depth,
                resolution: 0,
                light_space: Mat4::IDENTITY,
            };
            map.set_resolution(gl, resolution);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::TEXTURE_2D,
                Some(depth),
                0,
            );
            // Depth only, so there is no color to draw or read
            gl.draw_buffer(glow::NONE);
            gl.read_buffer(glow::NONE);
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                eprintln!("Error: shadow map framebuffer is not complete");
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            map
        }
    }

    /// Reallocates the depth texture when the size changes. The FBO keeps
    /// pointing at the same texture, so it needs no change
    pub(super) fn set_resolution(&mut self, gl: &glow::Context, resolution: i32) {
        let resolution = resolution.clamp(16, 8192);
        if resolution == self.resolution {
            return;
        }
        self.resolution = resolution;
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.depth));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::DEPTH_COMPONENT24 as i32,
                resolution,
                resolution,
                0,
                glow::DEPTH_COMPONENT,
                glow::UNSIGNED_INT,
                None,
            );
            for (param, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
                // Outside the map counts as fully lit
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_BORDER),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_BORDER),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, param, value as i32);
            }
            gl.tex_parameter_f32_slice(glow::TEXTURE_2D, glow::TEXTURE_BORDER_COLOR, &[1.0; 4]);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }

    /// Fits the light frustum to the sphere at `center` with `radius`, for
    /// light traveling along `direction`
    pub(super) fn update_light(&mut self, direction: Vec3, center: Vec3, radius: f32) {
        self.light_space = light_space_matrix(direction, center, radius);
    }

    /// Binds the FBO, sets the viewport, and clears depth. With
    /// `cull_front`, only faces pointing away from the light go into the
    /// map, which removes most acne on lit surfaces
    pub(super) fn begin(&self, gl: &glow::Context, cull_front: bool) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, self.resolution, self.resolution);
            gl.depth_mask(true);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(if cull_front { glow::FRONT } else { glow::BACK });
        }
    }

    /// Restores back-face culling. The caller binds the next framebuffer
    pub(super) fn end(&self, gl: &glow::Context) {
        unsafe { gl.cull_face(glow::BACK) };
    }

    pub(super) fn depth(&self) -> NativeTexture {
        self.depth
    }

    pub(super) fn light_space(&self) -> Mat4 {
        self.light_space
    }

    pub(super) fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.depth);
            gl.delete_framebuffer(self.fbo);
        }
    }
}

/// Projection times view for a directional light traveling along
/// `direction` that covers the sphere at `center` with `radius`
pub(super) fn light_space_matrix(direction: Vec3, center: Vec3, radius: f32) -> Mat4 {
    let dir = direction.normalize();
    // A little slack so nothing touches the edges
    let pad = radius.max(1e-3) * 1.1;
    let eye = center - dir * (2.0 * pad);

    let up = if dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    let view = Mat4::look_at_rh(eye, center, up);
    // The sphere spans distances pad to 3 pad from the eye
    let proj = Mat4::orthographic_rh_gl(-pad, pad, -pad, pad, pad * 0.5, pad * 3.5);
    proj * view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounding_sphere_fits_inside_the_light_frustum() {
        let center = Vec3::new(1.0, -2.0, 0.5);
        let radius = 6.0;
        for direction in [
            Vec3::new(-0.6, -0.5, -0.6),
            Vec3::NEG_Y,
            Vec3::new(0.0, 1.0, 0.001),
            Vec3::X,
        ] {
            let m = light_space_matrix(direction, center, radius);
            for offset in [
                Vec3::X,
                Vec3::NEG_X,
                Vec3::Y,
                Vec3::NEG_Y,
                Vec3::Z,
                Vec3::NEG_Z,
                Vec3::ONE.normalize(),
            ] {
                let p = m.project_point3(center + offset * radius);
                assert!(
                    p.abs().max_element() < 1.0,
                    "{p} outside for direction {direction}"
                );
            }
        }
    }

    #[test]
    fn nearer_to_the_sun_means_smaller_depth() {
        let direction = Vec3::new(0.3, -1.0, 0.2);
        let m = light_space_matrix(direction, Vec3::ZERO, 5.0);
        let toward_sun = m.project_point3(-direction.normalize() * 4.0);
        let away = m.project_point3(direction.normalize() * 4.0);
        assert!(toward_sun.z < away.z);
    }
}
