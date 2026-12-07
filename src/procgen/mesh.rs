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
///
/// Each vertex also has a paint color and a paint mask. The fragment shader
/// shows the paint where the interpolated mask passes 0.5, so painted edges
/// stay crisp inside a triangle instead of blending across it.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub colors: Vec<Vec3>,
    pub paint: Vec<Vec3>,
    pub mask: Vec<f32>,
    pub emissive: Vec<f32>,
    pub indices: Vec<u32>,
}

impl Mesh {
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

    /// Adds one unpainted vertex and returns its index
    pub fn push_vertex(&mut self, pos: Vec3, normal: Vec3, color: Vec3, emissive: f32) -> u32 {
        self.push_painted_vertex(pos, normal, color, color, 0.0, emissive)
    }

    /// Adds one vertex with `paint` over `color` where `mask` passes 0.5
    /// and returns its index
    pub fn push_painted_vertex(
        &mut self,
        pos: Vec3,
        normal: Vec3,
        color: Vec3,
        paint: Vec3,
        mask: f32,
        emissive: f32,
    ) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(pos);
        self.normals.push(normal);
        self.colors.push(color);
        self.paint.push(paint);
        self.mask.push(mask);
        self.emissive.push(emissive);
        index
    }

    /// Adds two triangles joining four existing vertices in order
    pub fn push_quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend_from_slice(&[a, b, c, a, c, d]);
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
        self.paint.extend_from_slice(&other.paint);
        self.mask.extend_from_slice(&other.mask);
        self.emissive.extend_from_slice(&other.emissive);
        self.indices
            .extend(other.indices.iter().map(|&index| index + offset));
    }

    /// Appends `parts` into one mesh, all in place
    pub fn merge(parts: impl IntoIterator<Item = Mesh>) -> Mesh {
        let mut mesh = Mesh::default();
        for part in parts {
            mesh.append(&part, Mat4::IDENTITY);
        }
        mesh
    }

    /// A copy of this mesh moved by `transform`
    pub fn transformed(&self, transform: Mat4) -> Mesh {
        let mut mesh = Mesh::default();
        mesh.append(self, transform);
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procgen::shapes::prism;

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
        let part = prism(4, 1.0, 0.0, 1.0, Vec3::ONE, 0.0);
        let mut mesh = part.clone();
        mesh.append(&part, Mat4::from_translation(Vec3::Y));

        let n = part.vertex_count();
        assert_eq!(mesh.vertex_count(), 2 * n);
        assert_eq!(mesh.indices[part.indices.len()], part.indices[0] + n as u32);
        assert_eq!(mesh.positions[n], part.positions[0] + Vec3::Y);
    }
}
