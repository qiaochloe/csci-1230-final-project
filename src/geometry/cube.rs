use super::Builder;
use glam::{Vec3, vec3};

// param1 is the subdivision along each edge of a face
const MIN_PARAM1: i32 = 1;

pub struct CubeBuilder {
    data: Vec<f32>,
    param1: i32,
}

impl Builder for CubeBuilder {
    fn new(param1: i32, _param2: i32) -> Self {
        CubeBuilder {
            data: Vec::new(),
            param1: param1.max(MIN_PARAM1),
        }
    }

    fn data(&mut self) -> &mut Vec<f32> {
        &mut self.data
    }

    fn build(mut self) -> Vec<f32> {
        self.make_cube();
        self.data
    }
}

impl CubeBuilder {
    fn make_cube(&mut self) {
        let ta = vec3(-0.5, 0.5, -0.5);
        let tb = vec3(0.5, 0.5, -0.5);
        let tc = vec3(-0.5, 0.5, 0.5);
        let td = vec3(0.5, 0.5, 0.5);

        let ba = vec3(-0.5, -0.5, -0.5);
        let bb = vec3(0.5, -0.5, -0.5);
        let bc = vec3(-0.5, -0.5, 0.5);
        let bd = vec3(0.5, -0.5, 0.5);

        self.make_face(tc, td, bc, bd);
        self.make_face(td, tb, bd, bb);
        self.make_face(tb, ta, bb, ba);
        self.make_face(ta, tc, ba, bc);
        self.make_face(ta, tb, tc, td);
        self.make_face(bb, ba, bd, bc);
    }

    fn make_face(
        &mut self,
        top_left: Vec3,
        top_right: Vec3,
        _bottom_left: Vec3,
        bottom_right: Vec3,
    ) {
        let p1 = self.param1 as f32;
        let delta_x = (top_left - top_right) / p1;
        let delta_y = (bottom_right - top_right) / p1;

        // Given the level of tesellation, generate a tile
        for i in 0..self.param1 {
            for j in 0..self.param1 {
                let tr = top_right + delta_x * i as f32 + delta_y * j as f32;
                let tl = tr + delta_x;
                let br = tr + delta_y;
                let bl = br + delta_x;
                self.make_tile(tl, tr, bl, br);
            }
        }
    }

    fn make_tile(
        &mut self,
        top_left: Vec3,
        top_right: Vec3,
        bottom_left: Vec3,
        bottom_right: Vec3,
    ) {
        let n1 = (top_left - top_right)
            .cross(bottom_right - top_right)
            .normalize();
        let n2 = (bottom_left - top_left)
            .cross(top_right - top_left)
            .normalize();
        let n3 = (top_right - bottom_right)
            .cross(top_left - bottom_right)
            .normalize();
        let n4 = (bottom_right - bottom_left)
            .cross(top_left - bottom_left)
            .normalize();

        self.push_triangle((top_right, n1), (top_left, n2), (bottom_right, n3));
        self.push_triangle((top_left, n2), (bottom_left, n4), (bottom_right, n3));
    }
}
