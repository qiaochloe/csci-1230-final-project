use glam::{Mat3, Mat4, Vec3, Vec4};

use crate::utils::scenedata::SceneCameraData;

/// The scene's camera, with the keyboard and mouse movement applied on top of
/// the position and orientation the scene file specified
pub struct Camera {
    pos: Vec3,
    look: Vec3,
    up: Vec3,
    height_angle: f32,
}

impl Camera {
    /// Builds a camera from parsed scene data
    pub fn new(data: &SceneCameraData) -> Self {
        Camera {
            pos: data.pos.truncate(),
            look: data.look.truncate().normalize(),
            up: data.up.truncate().normalize(),
            height_angle: data.height_angle,
        }
    }

    /// Builds a camera at `pos` facing `target`, for when no scene file
    /// gives one
    pub fn looking_at(pos: Vec3, target: Vec3, up: Vec3, height_angle: f32) -> Self {
        Camera {
            pos,
            look: (target - pos).normalize(),
            up: up.normalize(),
            height_angle,
        }
    }

    /// Builds the view matrix from the camera's eye position, look direction,
    /// and up vector
    pub fn view_matrix(&self) -> Mat4 {
        let w = -self.look;
        let v = (self.up - w * self.up.dot(w)).normalize();
        let u = v.cross(w);

        let rotation = Mat4::from_cols(
            Vec4::new(u.x, v.x, w.x, 0.0),
            Vec4::new(u.y, v.y, w.y, 0.0),
            Vec4::new(u.z, v.z, w.z, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
        let translation = Mat4::from_cols(
            Vec4::new(1.0, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
            Vec4::new(-self.pos.x, -self.pos.y, -self.pos.z, 1.0),
        );

        rotation * translation
    }

    /// Builds the perspective projection matrix from the camera's vertical
    /// field of view, the given aspect ratio, and the near/far clip planes
    pub fn proj_matrix(&self, aspect: f32, near: f32, far: f32) -> Mat4 {
        let cot = 1.0 / (self.height_angle / 2.0).tan();

        Mat4::from_cols(
            Vec4::new(cot / aspect, 0.0, 0.0, 0.0),
            Vec4::new(0.0, cot, 0.0, 0.0),
            Vec4::new(0.0, 0.0, -(far + near) / (far - near), -1.0),
            Vec4::new(0.0, 0.0, -2.0 * far * near / (far - near), 0.0),
        )
    }

    pub fn pos(&self) -> Vec3 {
        self.pos
    }

    /// The direction the camera is facing, normalized
    pub fn look(&self) -> Vec3 {
        self.look
    }

    /// The camera's up direction, normalized but not yet orthogonalized
    /// against `look`
    pub fn up(&self) -> Vec3 {
        self.up
    }

    /// The vertical field of view, in radians
    pub fn height_angle(&self) -> f32 {
        self.height_angle
    }

    /// The camera's right-hand direction, matching the `u` axis that
    /// `view_matrix` builds
    pub fn right(&self) -> Vec3 {
        self.look.cross(self.up).normalize()
    }

    /// Turns the camera `angle` radians about `axis`
    pub fn rotate(&mut self, axis: Vec3, angle: f32) {
        let rotation = Self::rotation_about_axis(axis.normalize(), angle);
        self.look = (rotation * self.look).normalize();
        self.up = (rotation * self.up).normalize();
    }

    /// Moves the camera by `offset` without changing where it looks
    pub fn translate(&mut self, offset: Vec3) {
        self.pos += offset;
    }

    /// Rotation matrix for `angle` radians about the normalized `axis`
    fn rotation_about_axis(axis: Vec3, angle: f32) -> Mat3 {
        let (s, c) = angle.sin_cos();
        let t = 1.0 - c;
        let (x, y, z) = (axis.x, axis.y, axis.z);

        Mat3::from_cols(
            Vec3::new(t * x * x + c, t * x * y + s * z, t * x * z - s * y),
            Vec3::new(t * x * y - s * z, t * y * y + c, t * y * z + s * x),
            Vec3::new(t * x * z + s * y, t * y * z - s * x, t * z * z + c),
        )
    }
}
