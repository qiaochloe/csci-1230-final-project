use glam::Vec3;
use std::fs;

/// A triangle mesh loaded from a .obj file, flattened into the a list of
/// interleaved [pos, normal] vertices
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub data: Vec<f32>,
}

impl Mesh {
    /// Loads a triangle mesh from a .obj file. A file that cannot be read
    /// yields an empty mesh.
    pub fn load(path: &str) -> Mesh {
        let Ok(contents) = fs::read_to_string(path) else {
            println!("Could not open mesh file {}", path);
            return Mesh::default();
        };

        let mut positions: Vec<Vec3> = Vec::new();
        // Three position indices per triangle, in draw order
        let mut corners: Vec<usize> = Vec::new();

        for line in contents.lines() {
            let mut tokens = line.split_whitespace();
            match tokens.next() {
                Some("v") => {
                    if let Some(pos) = Self::parse_vec3(tokens) {
                        positions.push(pos);
                    }
                }
                Some("f") => {
                    let face: Vec<Option<usize>> = tokens
                        .map(|token| Self::parse_index(token, positions.len()))
                        .collect();

                    // Fan-triangulate
                    for k in 1..face.len().saturating_sub(1) {
                        if let (Some(a), Some(b), Some(c)) = (face[0], face[k], face[k + 1]) {
                            corners.extend([a, b, c]);
                        }
                    }
                }
                _ => {}
            }
        }

        // Every corner of a triangle gets that triangle's own face normal,
        // which flat shades the mesh the way the reference does
        let mut data = Vec::with_capacity(corners.len() * 6);
        for triangle in corners.chunks_exact(3) {
            let pos = [
                positions[triangle[0]],
                positions[triangle[1]],
                positions[triangle[2]],
            ];
            let normal = (pos[1] - pos[0]).cross(pos[2] - pos[0]).normalize_or_zero();

            for pos in pos {
                data.extend_from_slice(&[pos.x, pos.y, pos.z, normal.x, normal.y, normal.z]);
            }
        }

        Mesh { data }
    }

    /// Reads the first three floats of a "v" line
    fn parse_vec3<'a>(tokens: impl Iterator<Item = &'a str>) -> Option<Vec3> {
        let coords: Vec<f32> = tokens.filter_map(|token| token.parse().ok()).collect();
        (coords.len() >= 3).then(|| Vec3::new(coords[0], coords[1], coords[2]))
    }

    /// Reads the position index of one face token, which is "v", "v/vt",
    /// "v//vn" or "v/vt/vn". Indices are 1-based, and negative ones count
    /// back from the end. Returns None when out of range.
    fn parse_index(token: &str, count: usize) -> Option<usize> {
        let i = token.split('/').next()?.parse::<i32>().ok()?;
        let index = if i > 0 { i - 1 } else { count as i32 + i };
        (index >= 0 && (index as usize) < count).then_some(index as usize)
    }
}
