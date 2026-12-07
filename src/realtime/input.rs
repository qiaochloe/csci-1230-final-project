use super::{Realtime, SPIN_SPEED};
use crate::camera::CameraMode;
use crate::settings::{Settings, ViewMode};
use glam::{Vec2, Vec3};
use std::time::Instant;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// How fast to move the first-person camera in world units per second
const CAMERA_SPEED: f32 = 5.0;

/// How far a dragged mouse turns the first-person view in radians per pixel
const LOOK_SENSITIVITY: f32 = 0.005;

/// How far a right drag moves the sun, in degrees per pixel
const SUN_DRAG_SENSITIVITY: f32 = 0.2;

/// How far one arrow key press moves the sun, in degrees. Shift moves it
/// by the fine step instead
const SUN_KEY_STEP: f32 = 5.0;
const SUN_KEY_FINE_STEP: f32 = 1.0;

/// Number keys that pick the debug view, in `ViewMode::ALL` order
const VIEW_KEYS: [KeyCode; 6] = [
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
];

// The handlers that can change a setting take the app's `Settings` and
// return whether they changed it. The caller then passes the settings back
// through `settings_changed`, so the sidebar always shows the current values
impl Realtime {
    /// `repeat` is set for key repeats from holding a key down. Returns
    /// whether `settings` changed
    pub fn key_press_event(&mut self, key: KeyCode, repeat: bool, settings: &mut Settings) -> bool {
        // Arrow keys move the sun. Repeats are fine, so holding one sweeps it
        let step = if self.is_held(KeyCode::ShiftLeft) || self.is_held(KeyCode::ShiftRight) {
            SUN_KEY_FINE_STEP
        } else {
            SUN_KEY_STEP
        };
        let sun_move = match key {
            KeyCode::ArrowLeft => Some((-step, 0.0)),
            KeyCode::ArrowRight => Some((step, 0.0)),
            KeyCode::ArrowUp => Some((0.0, step)),
            KeyCode::ArrowDown => Some((0.0, -step)),
            _ => None,
        };
        if let Some((d_azimuth, d_elevation)) = sun_move {
            settings.sun.nudge(d_azimuth, d_elevation);
            return true;
        }

        // A repeat would otherwise toggle modes over and over
        if repeat {
            return false;
        }
        self.key_map.insert(key, true);

        if key == KeyCode::KeyC {
            settings.camera_mode = settings.camera_mode.toggled();
            return true;
        }
        if let Some(i) = VIEW_KEYS.iter().position(|&k| k == key) {
            settings.post.view_mode = ViewMode::ALL[i];
            return true;
        }
        false
    }

    pub fn key_release_event(&mut self, key: KeyCode) {
        self.key_map.insert(key, false);
    }

    /// Lets go of every key and button. A key released while another window
    /// has focus sends no release event, so without this the camera would
    /// keep sliding
    pub fn focus_lost(&mut self) {
        for held in self.key_map.values_mut() {
            *held = false;
        }
        self.mouse_down = false;
        self.sun_drag = false;
    }

    fn is_held(&self, key: KeyCode) -> bool {
        self.key_map.get(&key).copied().unwrap_or(false)
    }

    /// Left drag turns the camera and right drag moves the sun
    pub fn mouse_press_event(&mut self, button: MouseButton, x: f32, y: f32) {
        match button {
            MouseButton::Left => self.mouse_down = true,
            MouseButton::Right => self.sun_drag = true,
            _ => return,
        }
        self.prev_mouse_pos = Vec2::new(x, y);
    }

    pub fn mouse_release_event(&mut self, button: MouseButton) {
        match button {
            MouseButton::Left => self.mouse_down = false,
            MouseButton::Right => self.sun_drag = false,
            _ => {}
        }
    }

    /// Sets where the scene is drawn in the window, in physical pixels with
    /// y measured from the top
    pub fn set_view_rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.view_rect = [x, y, width.max(1.0), height.max(1.0)];
    }

    /// Maps a window position to [-1, 1] over the scene view with y up.
    /// Both axes use the shorter side, so the arcball stays round
    fn to_ndc(&self, p: Vec2) -> Vec2 {
        let [x, y, w, h] = self.view_rect;
        let s = w.min(h);
        Vec2::new((2.0 * (p.x - x) - w) / s, (h - 2.0 * (p.y - y)) / s)
    }

    /// `x` and `y` are in physical pixels from the window's top left.
    /// Returns whether `settings` changed
    pub fn mouse_move_event(&mut self, x: f32, y: f32, settings: &mut Settings) -> bool {
        let pos = Vec2::new(x, y);
        let prev = self.prev_mouse_pos;
        self.prev_mouse_pos = pos;
        let delta = pos - prev;

        // Right drag moves the sun. Across changes azimuth and up and down
        // changes elevation
        if self.sun_drag && !self.mouse_down {
            settings.sun.nudge(
                delta.x * SUN_DRAG_SENSITIVITY,
                -delta.y * SUN_DRAG_SENSITIVITY,
            );
            return true;
        }
        if !self.mouse_down {
            return false;
        }

        let (prev_ndc, curr_ndc) = (self.to_ndc(prev), self.to_ndc(pos));
        if let Some(camera) = &mut self.camera {
            match camera.mode() {
                CameraMode::Orbit => camera.arcball_rotate(prev_ndc, curr_ndc),
                CameraMode::FirstPerson => camera.mouse_look(delta.x, delta.y, LOOK_SENSITIVITY),
            }
        }
        false
    }

    /// Positive steps zoom in
    pub fn wheel_event(&mut self, steps: f32) {
        if let Some(camera) = &mut self.camera {
            camera.zoom(steps);
        }
    }

    pub fn timer_event(&mut self) {
        let elapsed = self.last_tick.elapsed();
        let delta_time = elapsed.as_secs_f32();
        self.last_tick = Instant::now();

        if self.spin {
            self.spin_angle = (self.spin_angle + SPIN_SPEED * delta_time) % std::f32::consts::TAU;
        }

        // Sum every held direction so that pressing W+A moves diagonally.
        // x is right, y is up, and z is forward
        let mut direction = Vec3::ZERO;
        for (key, offset) in [
            (KeyCode::KeyW, Vec3::Z),
            (KeyCode::KeyS, Vec3::NEG_Z),
            (KeyCode::KeyA, Vec3::NEG_X),
            (KeyCode::KeyD, Vec3::X),
            (KeyCode::Space, Vec3::Y),
            (KeyCode::ControlLeft, Vec3::NEG_Y),
            (KeyCode::ControlRight, Vec3::NEG_Y),
        ] {
            if self.is_held(key) {
                direction += offset;
            }
        }

        if let Some(camera) = &mut self.camera {
            // Normalized inside, so diagonal movement isn't faster
            camera.move_local(direction, CAMERA_SPEED * delta_time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ndc_is_centered_on_the_view_rect() {
        let mut realtime = Realtime::new();
        realtime.set_view_rect(100.0, 50.0, 400.0, 300.0);
        let center = realtime.to_ndc(Vec2::new(300.0, 200.0));
        assert!(center.abs_diff_eq(Vec2::ZERO, 1e-5));
        // The top of the view is +1, measured on the shorter side
        let top = realtime.to_ndc(Vec2::new(300.0, 50.0));
        assert!(top.abs_diff_eq(Vec2::new(0.0, 1.0), 1e-5));
        let right = realtime.to_ndc(Vec2::new(450.0, 200.0));
        assert!(right.abs_diff_eq(Vec2::new(1.0, 0.0), 1e-5));
    }

    #[test]
    fn keys_change_settings() {
        let mut realtime = Realtime::new();
        let mut settings = Settings::new();

        assert!(realtime.key_press_event(KeyCode::KeyC, false, &mut settings));
        assert_eq!(settings.camera_mode, CameraMode::FirstPerson);
        // Holding C does not flip it back
        assert!(!realtime.key_press_event(KeyCode::KeyC, true, &mut settings));
        assert_eq!(settings.camera_mode, CameraMode::FirstPerson);

        assert!(realtime.key_press_event(KeyCode::Digit5, false, &mut settings));
        assert_eq!(settings.post.view_mode, ViewMode::ShadowMap);

        let azimuth = settings.sun.azimuth;
        assert!(realtime.key_press_event(KeyCode::ArrowRight, true, &mut settings));
        assert!((settings.sun.azimuth - (azimuth + SUN_KEY_STEP)).abs() < 1e-4);

        assert!(!realtime.key_press_event(KeyCode::KeyW, false, &mut settings));
        realtime.focus_lost();
        assert!(!realtime.is_held(KeyCode::KeyW));
    }
}
