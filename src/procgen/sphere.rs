//! Directions on the unit sphere shared by the asteroid and the placer

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::noise::Rng;

/// Turn between neighbors of a golden angle spiral, so points never bunch up
pub const GOLDEN_ANGLE: f32 = PI * (3.0 - 2.236_068);

/// Angle in radians between two directions
pub fn angle_between(a: Vec3, b: Vec3) -> f32 {
    a.normalize().dot(b.normalize()).clamp(-1.0, 1.0).acos()
}

/// A direction at angle `dist` from `center` in a random heading
pub fn around(rng: &mut Rng, center: Vec3, dist: f32) -> Vec3 {
    let (t1, t2) = center.any_orthonormal_pair();
    let a = rng.range(0.0, TAU);
    (center * dist.cos() + (t1 * a.cos() + t2 * a.sin()) * dist.sin()).normalize()
}

/// Uniformly random direction
pub fn random_dir(rng: &mut Rng) -> Vec3 {
    let z = rng.range(-1.0, 1.0);
    let phi = rng.range(0.0, TAU);
    let ring = (1.0 - z * z).sqrt();
    Vec3::new(ring * phi.cos(), ring * phi.sin(), z)
}

/// Evenly spread directions on the unit sphere
pub fn fibonacci(count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
            let ring = (1.0 - y * y).sqrt();
            let a = GOLDEN_ANGLE * i as f32;
            Vec3::new(ring * a.cos(), y, ring * a.sin())
        })
        .collect()
}

/// Walks the great circle from `a` to `b`, which are `theta` apart, to
/// fraction `t`
pub fn slerp(a: Vec3, b: Vec3, theta: f32, t: f32) -> Vec3 {
    if theta < 1e-4 {
        return a;
    }
    ((a * ((1.0 - t) * theta).sin() + b * (t * theta).sin()) / theta.sin()).normalize()
}
