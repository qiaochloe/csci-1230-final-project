use super::Builder;
use glam::vec3;
use std::f32::consts::PI;

// param1 is the number of bands along the height
const MIN_PARAM1: i32 = 1;
// param2 is the number of wedges along the circumference
const MIN_PARAM2: i32 = 3;

pub struct CylinderBuilder {
    data: Vec<f32>,
    param1: i32,
    param2: i32,
    radius: f32,
}

impl Builder for CylinderBuilder {
    fn new(param1: i32, param2: i32) -> Self {
        CylinderBuilder {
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
        self.make_cylinder();
        self.data
    }
}

impl CylinderBuilder {
    fn make_cylinder(&mut self) {
        for j in 0..self.param2 {
            let current_theta = 2.0 * PI / self.param2 as f32 * j as f32;
            let next_theta = 2.0 * PI / self.param2 as f32 * (j + 1) as f32;
            self.make_wedge(current_theta, next_theta);
        }
    }

    fn make_wedge(&mut self, current_theta: f32, next_theta: f32) {
        self.make_side_slice(current_theta, next_theta);
        self.make_cap_slice(current_theta, next_theta, 0.5);
        self.make_cap_slice(current_theta, next_theta, -0.5);
    }

    // The two caps share a theta parameterization, so their triangles have to
    // wind opposite ways for both to face outward
    fn make_cap_slice(&mut self, current_theta: f32, next_theta: f32, y: f32) {
        let (cos_c, sin_c) = (current_theta.cos(), current_theta.sin());
        let (cos_n, sin_n) = (next_theta.cos(), next_theta.sin());
        let up = y > 0.0;
        let normal = vec3(0.0, if up { 1.0 } else { -1.0 }, 0.0);

        // i represents which ring (from center to edge) of the cap is being built
        for i in 0..self.param1 {
            let r1 = self.radius * i as f32 / self.param1 as f32;
            let r2 = self.radius * (i + 1) as f32 / self.param1 as f32;

            let ic = vec3(r1 * cos_c, y, r1 * sin_c);
            let inner = vec3(r1 * cos_n, y, r1 * sin_n);
            let oc = vec3(r2 * cos_c, y, r2 * sin_c);
            let on = vec3(r2 * cos_n, y, r2 * sin_n);

            // The innermost ring's "inner" vertices both collapse to the center
            // point, so the second triangle would be degenerate there.
            if up {
                self.push_triangle((ic, normal), (on, normal), (oc, normal));
                if i > 0 {
                    self.push_triangle((ic, normal), (inner, normal), (on, normal));
                }
            } else {
                self.push_triangle((ic, normal), (oc, normal), (on, normal));
                if i > 0 {
                    self.push_triangle((ic, normal), (on, normal), (inner, normal));
                }
            }
        }
    }

    fn make_side_slice(&mut self, current_theta: f32, next_theta: f32) {
        let nc = vec3(current_theta.cos(), 0.0, current_theta.sin());
        let nn = vec3(next_theta.cos(), 0.0, next_theta.sin());

        // i represents which band (ring) of the side slice is being built
        for i in 0..self.param1 {
            let y1 = -0.5 + i as f32 / self.param1 as f32;
            let y2 = -0.5 + (i + 1) as f32 / self.param1 as f32;

            let bc = vec3(self.radius * nc.x, y1, self.radius * nc.z);
            let bn = vec3(self.radius * nn.x, y1, self.radius * nn.z);
            let tc = vec3(self.radius * nc.x, y2, self.radius * nc.z);
            let tn = vec3(self.radius * nn.x, y2, self.radius * nn.z);

            self.push_triangle((bc, nc), (tc, nc), (bn, nn));
            self.push_triangle((tc, nc), (tn, nn), (bn, nn));
        }
    }
}
