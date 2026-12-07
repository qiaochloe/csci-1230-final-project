use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4};

use crate::utils::scenedata::SceneCameraData;

/// Steepest the first-person camera may look up or down, as the sine of
/// the pitch. Looking straight up would make yaw undefined
const MAX_PITCH_SIN: f32 = 0.9998; // About 89 degrees

/// How far one scroll step moves the first-person camera, in world units
const FIRST_PERSON_ZOOM_STEP: f32 = 1.0;

/// How the mouse and keyboard move the camera
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum CameraMode {
    /// Arcball rotation around a target, scroll to zoom
    #[default]
    Orbit,
    /// Free flight with WASD, drag to look
    FirstPerson,
}

impl CameraMode {
    pub fn toggled(self) -> Self {
        match self {
            CameraMode::Orbit => CameraMode::FirstPerson,
            CameraMode::FirstPerson => CameraMode::Orbit,
        }
    }
}

/// A camera with two modes. Switching modes keeps the camera where it is,
/// so the view never jumps.
///
/// Both modes share one orientation, the rotation from camera space to world
/// space. The camera looks down its local -z with +y up, like OpenGL.
pub struct Camera {
    mode: CameraMode,
    /// Vertical field of view in radians
    height_angle: f32,
    rotation: Quat,

    // Orbit state. The eye sits at `target + rotation * (0, 0, distance)`
    target: Vec3,
    distance: f32,
    min_distance: f32,
    max_distance: f32,

    // First-person state
    position: Vec3,
}

impl Camera {
    /// A first-person camera at the pose a scene file gives. The file's up
    /// vector is kept, so a tilted camera stays tilted
    pub fn new(data: &SceneCameraData) -> Self {
        let pos = data.pos.truncate();
        let rotation = look_rotation(data.look.truncate(), data.up.truncate());
        Camera {
            mode: CameraMode::FirstPerson,
            height_angle: data.height_angle,
            rotation,
            target: Vec3::ZERO,
            distance: pos.length().max(0.01),
            min_distance: 0.01,
            max_distance: f32::MAX,
            position: pos,
        }
    }

    /// An orbit camera around `target` at `distance`. `yaw` turns about
    /// world up from +z and positive `pitch` lifts the camera above the
    /// target. Angles are in radians
    pub fn orbit(target: Vec3, distance: f32, yaw: f32, pitch: f32, height_angle: f32) -> Self {
        let mut camera = Camera {
            mode: CameraMode::Orbit,
            height_angle,
            rotation: Quat::IDENTITY,
            target,
            distance,
            min_distance: 0.01,
            max_distance: f32::MAX,
            position: Vec3::ZERO,
        };
        camera.set_orbit_angles(yaw, pitch);
        camera.position = camera.pos();
        camera
    }

    pub fn mode(&self) -> CameraMode {
        self.mode
    }

    /// Switches mode in place. Entering first person keeps the eye and
    /// look direction but levels the horizon. Entering orbit keeps the eye
    /// and turns it to face the target
    pub fn set_mode(&mut self, mode: CameraMode) {
        if mode == self.mode {
            return;
        }
        match mode {
            CameraMode::FirstPerson => {
                self.position = self.pos();
                self.rotation = level_rotation(self.forward());
            }
            CameraMode::Orbit => {
                let to_target = self.target - self.position;
                let d = to_target.length();
                self.distance = d.clamp(self.min_distance, self.max_distance);
                if d > 1e-4 {
                    self.rotation = look_rotation(to_target / d, Vec3::Y);
                }
            }
        }
        self.mode = mode;
    }

    /// Where the eye is in world space
    pub fn pos(&self) -> Vec3 {
        match self.mode {
            CameraMode::Orbit => self.target + self.rotation * Vec3::new(0.0, 0.0, self.distance),
            CameraMode::FirstPerson => self.position,
        }
    }

    /// The direction the camera looks, normalized
    pub fn forward(&self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }

    /// The camera's up direction, normalized and orthogonal to `forward`
    pub fn up(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }

    /// The camera's right-hand direction
    pub fn right(&self) -> Vec3 {
        self.rotation * Vec3::X
    }

    /// The vertical field of view, in radians
    pub fn height_angle(&self) -> f32 {
        self.height_angle
    }

    /// Moves the world into camera space
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::from_quat(self.rotation.conjugate()) * Mat4::from_translation(-self.pos())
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

    // Orbit controls

    /// Bounds the orbit distance, so zooming cannot enter the asteroid
    pub fn set_orbit_limits(&mut self, min_distance: f32, max_distance: f32) {
        self.min_distance = min_distance.max(0.01);
        self.max_distance = max_distance.max(self.min_distance);
        self.distance = self.distance.clamp(self.min_distance, self.max_distance);
    }

    /// Places the orbit camera by angles in radians. See `orbit`
    pub fn set_orbit_angles(&mut self, yaw: f32, pitch: f32) {
        // Tilting by -pitch about x lifts (0, 0, d) up, then yaw turns it
        self.rotation = (Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch)).normalize();
    }

    /// Arcball rotation for a mouse drag between two points in [-1, 1]
    /// with y up. Dragging turns the target under the mouse
    pub fn arcball_rotate(&mut self, prev_ndc: Vec2, curr_ndc: Vec2) {
        if self.mode != CameraMode::Orbit {
            return;
        }
        let p0 = project_to_arcball(prev_ndc);
        let p1 = project_to_arcball(curr_ndc);
        let axis = p0.cross(p1);
        let len = axis.length();
        if len < 1e-6 {
            return;
        }
        // Shoemake's arcball turns by twice the angle between the points
        let angle = 2.0 * p0.dot(p1).clamp(-1.0, 1.0).acos();
        // Turning the target by q in camera space is the same as turning
        // the camera by the inverse of q
        let inverse = Quat::from_axis_angle(axis / len, -angle);
        self.rotation = (self.rotation * inverse).normalize();
    }

    /// Positive steps move closer. Orbit scales the distance and first
    /// person moves forward
    pub fn zoom(&mut self, steps: f32) {
        match self.mode {
            CameraMode::Orbit => {
                self.distance = (self.distance * 0.9f32.powf(steps))
                    .clamp(self.min_distance, self.max_distance);
            }
            CameraMode::FirstPerson => {
                self.position += self.forward() * steps * FIRST_PERSON_ZOOM_STEP;
            }
        }
    }

    // First-person controls

    /// Moves along `local`, where x is right, y is world up, and z is
    /// forward. Does nothing in orbit mode
    pub fn move_local(&mut self, local: Vec3, distance: f32) {
        if self.mode != CameraMode::FirstPerson || local.length_squared() < 1e-12 {
            return;
        }
        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let offset = right * local.x + Vec3::Y * local.y + forward * local.z;
        self.position += offset.normalize_or_zero() * distance;
    }

    /// Turns the view by a mouse movement in pixels. Moving right looks
    /// right and moving down looks down. Does nothing in orbit mode
    pub fn mouse_look(&mut self, dx: f32, dy: f32, radians_per_pixel: f32) {
        if self.mode != CameraMode::FirstPerson {
            return;
        }
        // Yaw turns about world up, so the horizon stays level
        let yaw = Quat::from_rotation_y(-dx * radians_per_pixel);
        self.rotation = (yaw * self.rotation).normalize();

        // Pitch turns about the camera's right axis, clamped short of the
        // poles so the camera never tips over
        let max_pitch = MAX_PITCH_SIN.asin();
        let pitch = self.forward().y.clamp(-1.0, 1.0).asin();
        let target = (pitch - dy * radians_per_pixel).clamp(-max_pitch, max_pitch);
        let turn = Quat::from_axis_angle(self.right(), target - pitch);
        self.rotation = (turn * self.rotation).normalize();
    }
}

/// Rotation whose -z axis is `forward` and whose +y axis is as close to
/// `up` as possible
fn look_rotation(forward: Vec3, up: Vec3) -> Quat {
    let f = forward.normalize();
    // Any up that is parallel to forward gives no roll, so pick another
    let up = if f.cross(up).length_squared() < 1e-8 {
        if f.y.abs() < 0.99 { Vec3::Y } else { Vec3::Z }
    } else {
        up
    };
    let right = f.cross(up).normalize();
    let true_up = right.cross(f);
    Quat::from_mat3(&Mat3::from_cols(right, true_up, -f)).normalize()
}

/// Rotation looking along `forward` with world up as up, with the pitch
/// kept off the poles
fn level_rotation(forward: Vec3) -> Quat {
    let f = forward.normalize();
    let horizontal = Vec2::new(f.x, f.z);
    let horizontal = if horizontal.length_squared() < 1e-8 {
        Vec2::new(0.0, -1.0)
    } else {
        horizontal.normalize()
    };
    let y = f.y.clamp(-MAX_PITCH_SIN, MAX_PITCH_SIN);
    let flat = (1.0 - y * y).sqrt();
    let f = Vec3::new(horizontal.x * flat, y, horizontal.y * flat);
    look_rotation(f, Vec3::Y)
}

/// Maps a point in [-1, 1] onto the unit hemisphere facing the viewer.
/// Points outside the unit circle land on its rim
fn project_to_arcball(ndc: Vec2) -> Vec3 {
    let d2 = ndc.length_squared();
    if d2 <= 1.0 {
        ndc.extend((1.0 - d2).sqrt())
    } else {
        ndc.normalize().extend(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec4Swizzles;

    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-4)
    }

    #[test]
    fn orbit_angles_place_the_eye() {
        let camera = Camera::orbit(Vec3::ZERO, 10.0, 0.0, 0.0, 1.0);
        assert!(close(camera.pos(), Vec3::new(0.0, 0.0, 10.0)));
        assert!(close(camera.forward(), Vec3::NEG_Z));

        // Positive pitch is above the target, still looking at it
        let camera = Camera::orbit(Vec3::ZERO, 10.0, 0.0, 30f32.to_radians(), 1.0);
        assert!(camera.pos().y > 4.9);
        assert!(close(camera.forward(), -camera.pos().normalize()));

        // Yaw of 90 degrees moves the eye from +z to +x
        let camera = Camera::orbit(Vec3::ZERO, 10.0, 90f32.to_radians(), 0.0, 1.0);
        assert!(close(camera.pos(), Vec3::new(10.0, 0.0, 0.0)));
    }

    #[test]
    fn view_matrix_puts_the_target_in_front() {
        let target = Vec3::new(1.0, 2.0, 3.0);
        let camera = Camera::orbit(target, 5.0, 0.7, 0.3, 1.0);
        let in_view = (camera.view_matrix() * target.extend(1.0)).xyz();
        assert!(close(in_view, Vec3::new(0.0, 0.0, -5.0)), "{in_view}");
    }

    #[test]
    fn scene_file_camera_matches_look_and_up() {
        let data = SceneCameraData {
            pos: Vec4::new(3.0, 4.0, 5.0, 1.0),
            look: Vec4::new(-3.0, -4.0, -5.0, 0.0),
            up: Vec4::new(0.0, 1.0, 0.0, 0.0),
            height_angle: 0.5,
            ..Default::default()
        };
        let camera = Camera::new(&data);
        assert_eq!(camera.mode(), CameraMode::FirstPerson);
        assert!(close(camera.pos(), Vec3::new(3.0, 4.0, 5.0)));
        assert!(close(
            camera.forward(),
            Vec3::new(-3.0, -4.0, -5.0).normalize()
        ));
        // The origin is straight ahead
        let origin = (camera.view_matrix() * Vec4::W).xyz();
        assert!(origin.x.abs() < 1e-4 && origin.y.abs() < 1e-4 && origin.z < 0.0);
    }

    #[test]
    fn switching_modes_keeps_the_eye_still() {
        let mut camera = Camera::orbit(Vec3::ZERO, 8.0, 0.4, 0.2, 1.0);
        let eye = camera.pos();
        let forward = camera.forward();

        camera.set_mode(CameraMode::FirstPerson);
        assert!(close(camera.pos(), eye));
        assert!(close(camera.forward(), forward));

        camera.move_local(Vec3::Z, 2.0);
        let moved = camera.pos();
        assert!(close(moved, eye + forward * 2.0));

        camera.set_mode(CameraMode::Orbit);
        assert!(close(camera.pos(), moved));
        assert!(close(camera.forward(), -moved.normalize()));
    }

    #[test]
    fn arcball_drag_right_turns_the_camera_left() {
        let mut camera = Camera::orbit(Vec3::ZERO, 10.0, 0.0, 0.0, 1.0);
        camera.arcball_rotate(Vec2::ZERO, Vec2::new(0.2, 0.0));
        let eye = camera.pos();
        // The target turns right under the mouse, so the eye swings to -x
        assert!(eye.x < -1.0, "{eye}");
        assert!((eye.length() - 10.0).abs() < 1e-3);
        assert!(close(camera.forward(), -eye.normalize()));
    }

    #[test]
    fn zoom_respects_the_limits() {
        let mut camera = Camera::orbit(Vec3::ZERO, 10.0, 0.0, 0.0, 1.0);
        camera.set_orbit_limits(5.0, 20.0);
        camera.zoom(100.0);
        assert!((camera.pos().length() - 5.0).abs() < 1e-4);
        camera.zoom(-100.0);
        assert!((camera.pos().length() - 20.0).abs() < 1e-4);
    }

    #[test]
    fn mouse_look_turns_and_stops_at_the_pole() {
        let mut camera = Camera::orbit(Vec3::ZERO, 10.0, 0.0, 0.0, 1.0);
        camera.set_mode(CameraMode::FirstPerson);

        // Moving the mouse right looks right, toward +x
        camera.mouse_look(100.0, 0.0, 0.005);
        assert!(camera.forward().x > 0.4);

        // Moving it far down stops just short of straight down
        camera.mouse_look(0.0, 10_000.0, 0.005);
        let f = camera.forward();
        assert!(f.y < -0.5 && f.y >= -MAX_PITCH_SIN - 1e-4, "{f}");
        assert!(camera.up().y > 0.0, "camera flipped over");
    }
}
