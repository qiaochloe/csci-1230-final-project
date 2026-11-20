//! Hands the scene and camera to the ray tracer in `vendor/ray`.
//! - [`config`] turns the sidebar's settings into the .ini the ray tracer reads
//! - [`camera_data`] turns the live camera into the form it expects
//! - [`job`] then runs the render on a background thread
//! - [`viewer`] shows the render

pub mod config;
pub mod job;
mod viewer;
use crate::camera::Camera;
use ray::scene::data::SceneCameraData;
pub use viewer::RaytraceViewer;

/// The camera in the form the ray tracer's camera expects
pub fn camera_data(camera: &Camera) -> SceneCameraData {
    SceneCameraData {
        pos: camera.pos().extend(1.0),
        look: camera.look().extend(0.0),
        up: camera.up().extend(0.0),
        height_angle: camera.height_angle(),
        aperture: camera.aperture(),
        focal_length: camera.focal_length(),
    }
}
