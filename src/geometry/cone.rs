use super::Builder;
use glam::{Vec3, vec3};
use std::f32::consts::PI;

// param1 determines the number of height bands (and cap rings)
const MIN_PARAM1: i32 = 1;
// param2 determines the number of wedges around the figure (from the top view)
const MIN_PARAM2: i32 = 3;

pub struct ConeBuilder {
    data: Vec<f32>,
    param1: i32,
    param2: i32,
    radius: f32,
}

impl Builder for ConeBuilder {
    fn new(param1: i32, param2: i32) -> Self {
        ConeBuilder {
            data: Vec::new(),
            param1: param1.max(MIN_PARAM1),
            param2: param2.max(MIN_PARAM2),
            radius: 0.5,
        }
    }

    fn data(&mut self) -> &mut Vec<f32> {
        &mut self.data
    }

    fn build(mut self) -> Vec<f32> {
        self.make_cone();
        self.data
    }
}

impl ConeBuilder {
    fn make_cone(&mut self) {
        // For each value in param2, build a wedge from curr_theta to next_theta
        for j in 0..self.param2 {
            let curr_theta = 2.0 * PI / self.param2 as f32 * j as f32;
            let next_theta = 2.0 * PI / self.param2 as f32 * (j + 1) as f32;
            self.make_wedge(curr_theta, next_theta);
        }
    }

    fn make_wedge(&mut self, curr_theta: f32, next_theta: f32) {
        self.make_cap_slice(curr_theta, next_theta);
        self.make_slope_slice(curr_theta, next_theta);
    }

    fn make_cap_slice(&mut self, curr_theta: f32, next_theta: f32) {
        let (cos_c, sin_c) = (curr_theta.cos(), curr_theta.sin());
        let (cos_n, sin_n) = (next_theta.cos(), next_theta.sin());
        let y = -0.5;
        let normal = vec3(0.0, -1.0, 0.0);

        // i represents which ring (from center to edge) of the cap is being built
        for i in 0..self.param1 {
            let r1 = self.radius * i as f32 / self.param1 as f32;
            let r2 = self.radius * (i + 1) as f32 / self.param1 as f32;

            let ic = vec3(r1 * cos_c, y, r1 * sin_c);
            let inner = vec3(r1 * cos_n, y, r1 * sin_n);
            let oc = vec3(r2 * cos_c, y, r2 * sin_c);
            let on = vec3(r2 * cos_n, y, r2 * sin_n);

            self.push_triangle((ic, normal), (oc, normal), (on, normal));

            // The innermost ring's "inner" vertices both collapse to the center
            // point, so the second triangle would be degenerate there
            if i > 0 {
                self.push_triangle((ic, normal), (on, normal), (inner, normal));
            }
        }
    }

    fn make_slope_slice(&mut self, curr_theta: f32, next_theta: f32) {
        let (cos_c, sin_c) = (curr_theta.cos(), curr_theta.sin());
        let (cos_n, sin_n) = (next_theta.cos(), next_theta.sin());

        // i represents which band (ring) of the slope slice is being built
        for i in 0..self.param1 {
            let y1 = -0.5 + i as f32 / self.param1 as f32;
            let y2 = -0.5 + (i + 1) as f32 / self.param1 as f32;
            let r1 = self.radius * (0.5 - y1);
            let r2 = self.radius * (0.5 - y2);

            let bc = vec3(r1 * cos_c, y1, r1 * sin_c);
            let bn = vec3(r1 * cos_n, y1, r1 * sin_n);
            let tc = vec3(r2 * cos_c, y2, r2 * sin_c);
            let tn = vec3(r2 * cos_n, y2, r2 * sin_n);

            let nbc = Self::calc_normal(bc);
            let nbn = Self::calc_normal(bn);

            // The implicit normal formula is undefined at the apex,
            // so approximate the apex normal as the average of the
            // normals of the two adjacent base vertices instead
            let is_top_band = i == self.param1 - 1;
            let ntc = if is_top_band {
                (nbc + nbn).normalize()
            } else {
                Self::calc_normal(tc)
            };

            self.push_triangle((bc, nbc), (tc, ntc), (bn, nbn));

            if !is_top_band {
                let ntn = Self::calc_normal(tn);
                self.push_triangle((tc, ntc), (tn, ntn), (bn, nbn));
            }
        }
    }

    /// Normal of the cone's implicit slope surface x^2 + z^2 = (r*(0.5-y))^2
    /// at point `pt`, undefined at the apex
    fn calc_normal(pt: Vec3) -> Vec3 {
        let x_norm = 2.0 * pt.x;
        let y_norm = -(1.0 / 4.0) * (2.0 * pt.y - 1.0);
        let z_norm = 2.0 * pt.z;
        vec3(x_norm, y_norm, z_norm).normalize()
    }
}
