pub mod cone;
pub mod cube;
pub mod cylinder;
pub mod mesh;
pub mod sphere;
use glam::Vec3;

/// Holds the tessellation parameters for one primitive and returns
/// its vertex data as a flat list of interleaved [pos, normal] vertices
pub trait Builder {
    fn new(param1: i32, param2: i32) -> Self;
    fn build(self) -> Vec<f32>;
    fn data(&mut self) -> &mut Vec<f32>;

    /// Pushes one interleaved [pos, normal] vertex
    fn push_vertex(&mut self, pos: Vec3, normal: Vec3) {
        let data = self.data();
        data.push(pos.x);
        data.push(pos.y);
        data.push(pos.z);
        data.push(normal.x);
        data.push(normal.y);
        data.push(normal.z);
    }

    /// Pushes a triangle as three interleaved [pos, normal] vertices
    fn push_triangle(&mut self, v0: (Vec3, Vec3), v1: (Vec3, Vec3), v2: (Vec3, Vec3)) {
        self.push_vertex(v0.0, v0.1);
        self.push_vertex(v1.0, v1.1);
        self.push_vertex(v2.0, v2.1);
    }
}
