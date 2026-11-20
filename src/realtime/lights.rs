use glam::{Vec3, Vec4};
use glow::HasContext;

use super::uniforms::UniformLocations;
use crate::utils::scenedata::{SceneLightData, SceneLightKind};

// Light constants
const MAX_LIGHTS: usize = 8;
const LIGHT_DIRECTIONAL: i32 = 0;
const LIGHT_POINT: i32 = 1;
const LIGHT_SPOT: i32 = 2;

/// Every light in the scene flattened into the fixed-size arrays that the
/// shader's uniform arrays expect. Lights past MAX_LIGHTS are dropped.
pub(super) struct LightUniforms {
    num_lights: i32,
    positions: [f32; MAX_LIGHTS * 4],
    dirs: [f32; MAX_LIGHTS * 4],
    colors: [f32; MAX_LIGHTS * 4],
    functions: [f32; MAX_LIGHTS * 3],
    angles: [f32; MAX_LIGHTS],
    penumbras: [f32; MAX_LIGHTS],
    types: [i32; MAX_LIGHTS],
}

impl LightUniforms {
    /// Flattens the scene's lights into one array per uniform
    pub(super) fn pack(lights: &[SceneLightData]) -> Self {
        let mut packed = LightUniforms {
            num_lights: lights.len().min(MAX_LIGHTS) as i32,
            positions: [0.0; MAX_LIGHTS * 4],
            dirs: [0.0; MAX_LIGHTS * 4],
            colors: [0.0; MAX_LIGHTS * 4],
            functions: [0.0; MAX_LIGHTS * 3],
            angles: [0.0; MAX_LIGHTS],
            penumbras: [0.0; MAX_LIGHTS],
            types: [0; MAX_LIGHTS],
        };

        for (i, light) in lights.iter().take(MAX_LIGHTS).enumerate() {
            let (pos, dir, function, angle, penumbra, kind) = match light.kind {
                SceneLightKind::Point { pos, function } => (
                    Vec4::new(pos.x, pos.y, pos.z, 1.0),
                    Vec4::ZERO,
                    function,
                    0.0,
                    0.0,
                    LIGHT_POINT,
                ),
                SceneLightKind::Directional { dir } => (
                    Vec4::ZERO,
                    Vec4::new(dir.x, dir.y, dir.z, 0.0),
                    Vec3::ZERO,
                    0.0,
                    0.0,
                    LIGHT_DIRECTIONAL,
                ),
                SceneLightKind::Spot {
                    pos,
                    dir,
                    function,
                    penumbra,
                    angle,
                } => (
                    Vec4::new(pos.x, pos.y, pos.z, 1.0),
                    Vec4::new(dir.x, dir.y, dir.z, 0.0),
                    function,
                    angle,
                    penumbra,
                    LIGHT_SPOT,
                ),
            };

            packed.positions[i * 4..i * 4 + 4].copy_from_slice(&pos.to_array());
            packed.dirs[i * 4..i * 4 + 4].copy_from_slice(&dir.to_array());
            packed.colors[i * 4..i * 4 + 4].copy_from_slice(&light.color.to_array());
            packed.functions[i * 3..i * 3 + 3].copy_from_slice(&function.to_array());
            packed.angles[i] = angle;
            packed.penumbras[i] = penumbra;
            packed.types[i] = kind;
        }

        packed
    }

    /// Sends every light uniform to the currently bound shader program
    pub(super) unsafe fn upload(&self, gl: &glow::Context, locations: &UniformLocations) {
        unsafe {
            gl.uniform_1_i32(locations.num_lights.as_ref(), self.num_lights);
            gl.uniform_4_f32_slice(locations.light_pos.as_ref(), &self.positions);
            gl.uniform_4_f32_slice(locations.light_dir.as_ref(), &self.dirs);
            gl.uniform_4_f32_slice(locations.light_color.as_ref(), &self.colors);
            gl.uniform_3_f32_slice(locations.light_function.as_ref(), &self.functions);
            gl.uniform_1_f32_slice(locations.light_angle.as_ref(), &self.angles);
            gl.uniform_1_f32_slice(locations.light_penumbra.as_ref(), &self.penumbras);
            gl.uniform_1_i32_slice(locations.light_type.as_ref(), &self.types);
        }
    }
}
