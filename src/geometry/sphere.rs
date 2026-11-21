use super::Builder;
use glam::{Vec3, vec3};
use std::f32::consts::PI;

// param1 represents the number of latitude bands
const MIN_PARAM1: i32 = 2;
// param2 determines the number of wedges around the figure (from the top view)
const MIN_PARAM2: i32 = 3;

pub struct SphereBuilder {
    data: Vec<f32>,
    param1: i32,
    param2: i32,
    radius: f32,
}

impl Builder for SphereBuilder {
    fn new(param1: i32, param2: i32) -> Self {
        SphereBuilder {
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
        self.make_sphere();
        self.data
    }
}

impl SphereBuilder {
    fn make_sphere(&mut self) {
        // j represents the number of wedge segments
        for j in 0..self.param2 {
            let current_theta = 2.0 * PI / self.param2 as f32 * j as f32;
            let next_theta = 2.0 * PI / self.param2 as f32 * (j + 1) as f32;
            self.make_wedge(current_theta, next_theta);
        }
    }

    fn make_wedge(&mut self, current_theta: f32, next_theta: f32) {
        // i represents which latitude band of the wedge is being built
        for i in 0..self.param1 {
            let current_phi = PI / self.param1 as f32 * i as f32;
            let next_phi = PI / self.param1 as f32 * (i + 1) as f32;

            let x_tl = self.radius * current_phi.sin() * current_theta.cos();
            let x_tr = self.radius * current_phi.sin() * next_theta.cos();
            let x_bl = self.radius * next_phi.sin() * current_theta.cos();
            let x_br = self.radius * next_phi.sin() * next_theta.cos();

            let y_t = self.radius * current_phi.cos();
            let y_b = self.radius * next_phi.cos();

            let z_tl = -self.radius * current_phi.sin() * current_theta.sin();
            let z_tr = -self.radius * current_phi.sin() * next_theta.sin();
            let z_bl = -self.radius * next_phi.sin() * current_theta.sin();
            let z_br = -self.radius * next_phi.sin() * next_theta.sin();

            let tl = vec3(x_tl, y_t, z_tl);
            let tr = vec3(x_tr, y_t, z_tr);
            let bl = vec3(x_bl, y_b, z_bl);
            let br = vec3(x_br, y_b, z_br);

            self.make_tile(tl, tr, bl, br);
        }
    }

    fn make_tile(
        &mut self,
        top_left: Vec3,
        top_right: Vec3,
        bottom_left: Vec3,
        bottom_right: Vec3,
    ) {
        let n1 = top_right.normalize();
        let n2 = top_left.normalize();
        let n3 = bottom_right.normalize();
        let n4 = bottom_left.normalize();

        self.push_triangle((top_right, n1), (top_left, n2), (bottom_right, n3));
        self.push_triangle((top_left, n2), (bottom_left, n4), (bottom_right, n3));
    }
}
