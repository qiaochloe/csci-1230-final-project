//! Smooth blends between scalar fields

/// Polynomial smooth max with blend width `k`
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// Polynomial smooth min with blend width `k`
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    -smax(-a, -b, k)
}

/// Hermite step from 0 at `e0` to 1 at `e1`, like GLSL `smoothstep`
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
