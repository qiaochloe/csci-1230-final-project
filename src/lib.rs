pub mod camera;
pub mod geometry;
#[cfg(feature = "raytracer")]
pub mod raytrace;
pub mod realtime;
pub mod settings;
pub mod ui;
pub mod utils;

pub const ASPECT_RATIO: f32 = 3.0 / 4.0;
