use glam::Vec3;

pub use crate::camera::CameraMode;
use crate::realtime::{
    BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings,
};

/// What the composite pass shows
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ViewMode {
    #[default]
    Color = 0,
    Depth = 1,
    Normals = 2,
    Edges = 3,
    Bloom = 4,
    ShadowMap = 5,
}

impl ViewMode {
    /// Every mode, in the order of the number keys that select them
    pub const ALL: [ViewMode; 6] = [
        ViewMode::Color,
        ViewMode::Depth,
        ViewMode::Normals,
        ViewMode::Edges,
        ViewMode::Bloom,
        ViewMode::ShadowMap,
    ];
}

/// Settings for each post-processing pass, plus the debug view
#[derive(Clone, Copy, Default)]
pub struct PostSettings {
    pub outline: OutlineSettings,
    pub bloom: BloomSettings,
    pub tonemap: TonemapSettings,
    pub grade: GradeSettings,
    pub stars: StarSettings,
    pub view_mode: ViewMode,
}

/// The directional light that casts the shadow map, placed by its angles
/// so the UI and mouse can move it around the asteroid
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SunSettings {
    /// Degrees around world up, measured from +z toward +x
    pub azimuth: f32,
    /// Degrees above the horizon
    pub elevation: f32,
    /// Draws the sun disc in the sky
    pub show: bool,
}

impl Default for SunSettings {
    fn default() -> Self {
        // Up and to the left of the starting camera, which looks down -z.
        // Light travels along (0.8, -0.5, -0.35)
        SunSettings {
            azimuth: 294.0,
            elevation: 30.0,
            show: true,
        }
    }
}

impl SunSettings {
    pub const MIN_ELEVATION: f32 = -80.0;
    pub const MAX_ELEVATION: f32 = 89.0;

    /// Unit vector from the scene toward the sun
    pub fn to_sun(&self) -> Vec3 {
        let az = self.azimuth.to_radians();
        let el = self
            .elevation
            .clamp(Self::MIN_ELEVATION, Self::MAX_ELEVATION)
            .to_radians();
        Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos())
    }

    /// Unit vector the sunlight travels along, from the sun into the scene
    pub fn direction(&self) -> Vec3 {
        -self.to_sun()
    }

    /// Moves the sun by the given angles in degrees. Azimuth wraps around
    /// and elevation stops short of straight up and straight down
    pub fn nudge(&mut self, d_azimuth: f32, d_elevation: f32) {
        self.azimuth = (self.azimuth + d_azimuth).rem_euclid(360.0);
        self.elevation =
            (self.elevation + d_elevation).clamp(Self::MIN_ELEVATION, Self::MAX_ELEVATION);
    }
}

/// Shadow map from the sun
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ShadowSettings {
    pub enabled: bool,
    /// Width and height of the square depth map in texels
    pub map_size: i32,
    /// 0 is one hard tap, 1 filters 3 by 3 texels, 2 is 5 by 5, and so on
    pub pcf_radius: i32,
    /// Renders back faces into the map, which removes acne on lit surfaces
    pub cull_front: bool,
    /// Smallest depth bias, used on surfaces facing the sun
    pub bias_min: f32,
    /// Extra bias as the surface turns away from the sun
    pub bias_slope: f32,
}

impl ShadowSettings {
    pub const MAP_SIZES: [i32; 5] = [256, 512, 1024, 2048, 4096];
    pub const MAX_PCF_RADIUS: i32 = 4;
}

impl Default for ShadowSettings {
    fn default() -> Self {
        ShadowSettings {
            enabled: true,
            map_size: 2048,
            pcf_radius: 1,
            cull_front: true,
            bias_min: 0.0005,
            bias_slope: 0.005,
        }
    }
}

/// Banded lighting for generated geometry
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ToonSettings {
    /// False draws smooth shading with no rim light or glow
    pub enabled: bool,
    /// Lit bands above the shadow band. 1 gives two tones, lit and shade
    pub bands: i32,
    /// N dot L where the shadow band ends
    pub threshold: f32,
    /// Strength of the neon edge light
    pub rim_strength: f32,
    /// Multiplies the emissive strength baked into each vertex
    pub emissive_strength: f32,
}

impl Default for ToonSettings {
    fn default() -> Self {
        ToonSettings {
            enabled: true,
            bands: 1,
            threshold: 0.15,
            rim_strength: 0.6,
            emissive_strength: 1.0,
        }
    }
}

pub struct Settings {
    pub near_plane: f32,
    pub far_plane: f32,
    pub post: PostSettings,
    pub spin: bool,
    pub camera_mode: CameraMode,
    pub sun: SunSettings,
    pub shadow: ShadowSettings,
    pub toon: ToonSettings,
}

impl Settings {
    pub fn new() -> Self {
        let mut post = PostSettings::default();
        post.grade.enabled = true;
        post.grade.star_birbs();
        Settings {
            near_plane: 0.1,
            far_plane: 100.0,
            spin: true,
            post,
            camera_mode: CameraMode::default(),
            sun: SunSettings::default(),
            shadow: ShadowSettings::default(),
            toon: ToonSettings::default(),
        }
    }
}

impl Settings {
    /// Restores the defaults but keeps what the Basic section controls
    pub fn reset_advanced(&mut self) {
        let mut fresh = Settings::new();
        fresh.toon.enabled = self.toon.enabled;
        fresh.shadow.enabled = self.shadow.enabled;
        fresh.post.outline.enabled = self.post.outline.enabled;
        fresh.post.bloom.enabled = self.post.bloom.enabled;
        fresh.post.tonemap.enabled = self.post.tonemap.enabled;
        fresh.post.grade.enabled = self.post.grade.enabled;
        fresh.post.stars.enabled = self.post.stars.enabled;
        fresh.post.view_mode = self.post.view_mode;
        fresh.sun.show = self.sun.show;
        fresh.sun.azimuth = self.sun.azimuth;
        *self = fresh;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_direction_points_from_the_sun() {
        let sun = SunSettings {
            azimuth: 0.0,
            elevation: 90.0,
            show: true,
        };
        // Elevation is clamped below straight up, so the light falls
        // almost straight down
        let dir = sun.direction();
        assert!(dir.y < -0.99, "{dir}");
        assert!((dir.length() - 1.0).abs() < 1e-5);

        let horizon = SunSettings {
            azimuth: 90.0,
            elevation: 0.0,
            show: true,
        };
        assert!(horizon.to_sun().abs_diff_eq(Vec3::X, 1e-5));
    }

    #[test]
    fn nudge_wraps_azimuth_and_clamps_elevation() {
        let mut sun = SunSettings {
            azimuth: 350.0,
            elevation: 85.0,
            show: true,
        };
        sun.nudge(20.0, 20.0);
        assert!((sun.azimuth - 10.0).abs() < 1e-4);
        assert_eq!(sun.elevation, SunSettings::MAX_ELEVATION);

        sun.nudge(-30.0, -500.0);
        assert!((sun.azimuth - 340.0).abs() < 1e-4);
        assert_eq!(sun.elevation, SunSettings::MIN_ELEVATION);
    }
}
