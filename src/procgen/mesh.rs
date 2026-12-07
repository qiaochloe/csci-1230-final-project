use glam::{Mat3, Mat4, Vec3};

/// One drawn copy of a mesh. The tint multiplies every vertex color
#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub transform: Mat4,
    pub tint: Vec3,
}

impl Instance {
    /// A copy with no tint
    pub fn plain(transform: Mat4) -> Self {
        Instance {
            transform,
            tint: Vec3::ONE,
        }
    }
}

/// An indexed triangle mesh with a color and emissive strength per vertex.
/// This is the shared format for the asteroid and every prop archetype.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub colors: Vec<Vec3>,
    pub emissive: Vec<f32>,
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Wraps triangle soup from the builders in `geometry`, which is a flat
    /// list of interleaved [pos, normal] vertices, giving every vertex the
    /// same color and emissive strength
    pub fn from_soup(data: &[f32], color: Vec3, emissive: f32) -> Mesh {
        let mut mesh = Mesh::default();
        for vertex in data.chunks_exact(6) {
            let pos = Vec3::new(vertex[0], vertex[1], vertex[2]);
            let normal = Vec3::new(vertex[3], vertex[4], vertex[5]);
            let index = mesh.push_vertex(pos, normal, color, emissive);
            mesh.indices.push(index);
        }
        mesh
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    /// Distance from the origin to the farthest vertex
    pub fn radius(&self) -> f32 {
        self.positions
            .iter()
            .map(|p| p.length())
            .fold(0.0, f32::max)
    }

    /// Adds one vertex and returns its index
    pub fn push_vertex(&mut self, pos: Vec3, normal: Vec3, color: Vec3, emissive: f32) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(pos);
        self.normals.push(normal);
        self.colors.push(color);
        self.emissive.push(emissive);
        index
    }

    /// Adds a triangle with its own three vertices, all facing along the
    /// triangle's face normal. Counterclockwise corners face outward.
    pub fn push_flat_triangle(&mut self, corners: [Vec3; 3], colors: [Vec3; 3], emissive: f32) {
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize_or_zero();
        for (pos, color) in corners.into_iter().zip(colors) {
            let index = self.push_vertex(pos, normal, color, emissive);
            self.indices.push(index);
        }
    }

    /// Copies `other` into this mesh, moved by `transform`
    pub fn append(&mut self, other: &Mesh, transform: Mat4) {
        let offset = self.positions.len() as u32;
        // Normals transform by the inverse transpose
        let normal_matrix = Mat3::from_mat4(transform).inverse().transpose();

        self.positions.extend(
            other
                .positions
                .iter()
                .map(|&pos| transform.transform_point3(pos)),
        );
        self.normals.extend(
            other
                .normals
                .iter()
                .map(|&normal| (normal_matrix * normal).normalize_or_zero()),
        );
        self.colors.extend_from_slice(&other.colors);
        self.emissive.extend_from_slice(&other.emissive);
        self.indices
            .extend(other.indices.iter().map(|&index| index + offset));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Builder, cube::CubeBuilder};

    #[test]
    fn from_soup_keeps_every_vertex() {
        let soup = CubeBuilder::new(1, 1).build();
        let mesh = Mesh::from_soup(&soup, Vec3::ONE, 0.0);
        assert_eq!(mesh.vertex_count(), soup.len() / 6);
        assert_eq!(mesh.indices.len(), mesh.vertex_count());
    }

    #[test]
    fn radius_is_the_farthest_vertex() {
        let mut mesh = Mesh::default();
        mesh.push_vertex(Vec3::new(1.0, 0.0, 0.0), Vec3::X, Vec3::ONE, 0.0);
        mesh.push_vertex(Vec3::new(0.0, -3.0, 4.0), Vec3::X, Vec3::ONE, 0.0);
        assert_eq!(mesh.radius(), 5.0);
        assert_eq!(Mesh::default().radius(), 0.0);
    }

    #[test]
    fn append_offsets_indices_and_moves_positions() {
        let part = Mesh::from_soup(&CubeBuilder::new(1, 1).build(), Vec3::ONE, 0.0);
        let mut mesh = part.clone();
        mesh.append(&part, Mat4::from_translation(Vec3::Y));

        let n = part.vertex_count();
        assert_eq!(mesh.vertex_count(), 2 * n);
        assert_eq!(mesh.indices[n], part.indices[0] + n as u32);
        assert_eq!(mesh.positions[n], part.positions[0] + Vec3::Y);
    }
}
