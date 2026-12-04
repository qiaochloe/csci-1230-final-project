#![allow(dead_code)]
use super::{Realtime, SPIN_SPEED};
use glam::{Vec2, Vec3};
use std::time::Instant;
use winit::keyboard::KeyCode;

/// How fast to move the camera in world units per second
const CAMERA_SPEED: f32 = 5.0;

/// How far a dragged mouse rotates the camera in radians per pixel
const ROTATION_SENSITIVITY: f32 = 0.005;

impl Realtime {
    pub fn key_press_event(&mut self, key: KeyCode) {
        self.key_map.insert(key, true);
    }

    pub fn key_release_event(&mut self, key: KeyCode) {
        self.key_map.insert(key, false);
    }

    pub fn mouse_press_event(&mut self, x: f32, y: f32) {
        self.mouse_down = true;
        self.prev_mouse_pos = Vec2::new(x, y);
    }

    pub fn mouse_release_event(&mut self) {
        self.mouse_down = false;
    }

    pub fn mouse_move_event(&mut self, x: f32, y: f32) {
        if !self.mouse_down {
            return;
        }

        let pos = Vec2::new(x, y);
        let delta = pos - self.prev_mouse_pos;
        self.prev_mouse_pos = pos;

        let Some(camera) = &mut self.camera else {
            return;
        };

        // Mouse x rotates about the world up axis (0, 1, 0)
        // Mouse y about the axis perpendicular to look and up
        // Both angles are negated because screen axes run the opposite way
        // from the right-hand rule. y grows downward, and a positive rotation
        // about world up turns left
        camera.rotate(Vec3::Y, -delta.x * ROTATION_SENSITIVITY);
        let right = camera.right();
        camera.rotate(right, -delta.y * ROTATION_SENSITIVITY);
    }

    pub fn timer_event(&mut self) {
        let elapsed = self.last_tick.elapsed();
        let delta_time = elapsed.as_secs_f32();
        self.last_tick = Instant::now();

        if self.spin {
            self.spin_angle = (self.spin_angle + SPIN_SPEED * delta_time) % std::f32::consts::TAU;
        }

        let Some(camera) = &mut self.camera else {
            return;
        };

        // Sum every held direction so that pressing W+A moves diagonally,
        // then normalize so diagonal movement isn't faster than straight.
        let mut direction = Vec3::ZERO;
        for (key, offset) in [
            (KeyCode::KeyW, camera.look()),
            (KeyCode::KeyS, -camera.look()),
            (KeyCode::KeyA, -camera.right()),
            (KeyCode::KeyD, camera.right()),
            (KeyCode::Space, Vec3::Y),
            (KeyCode::ControlLeft, -Vec3::Y),
            (KeyCode::ControlRight, -Vec3::Y),
        ] {
            if self.key_map.get(&key).copied().unwrap_or(false) {
                direction += offset;
            }
        }

        if direction.length_squared() > 0.0 {
            camera.translate(direction.normalize() * CAMERA_SPEED * delta_time);
        }
    }
}
