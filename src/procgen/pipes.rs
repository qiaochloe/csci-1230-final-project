//! Pipes that hug the ground and join every piped building in a tree

use glam::{Mat4, Quat, Vec3};

use super::asteroid::AsteroidShape;
use super::mesh::Mesh;
use super::place::Site;
use super::props::Kind;
use super::shapes::{ball, capsule_disc, sweep};
use super::sphere::{angle_between, slerp};

/// Pipe tube radius in world units
const PIPE_RADIUS: f32 = 0.12;

/// Pipes longer than this angle in radians are left out so they stay local
const MAX_PIPE_ANGLE: f32 = 0.9;

/// Pipes between two hubs may run longer, so clusters join into one network
const HUB_PIPE_ANGLE: f32 = 1.5;

/// Glow of the fairy lights along pipes
const PIPE_LIGHT_GLOW: f32 = 2.5;

/// Builds every pipe into one mesh in world space
pub struct Pipes<'a> {
    shape: &'a AsteroidShape,
    color: Vec3,
    /// Ring around the pipe every few steps
    collar: Mesh,
    /// White and pink fairy lights that take turns between collars
    lights: [Mesh; 2],
    mesh: Mesh,
}

impl<'a> Pipes<'a> {
    /// Pipes that join every piped building in a tree. Pipes to docks and
    /// thrusters run in parallel bundles of three
    pub fn build(shape: &'a AsteroidShape, sites: &[Site], color: Vec3, collar: Vec3) -> Mesh {
        let light = |c: Vec3| ball(PIPE_RADIUS * 0.4, 0.0, c, PIPE_LIGHT_GLOW);
        let mut pipes = Pipes {
            shape,
            color,
            collar: capsule_disc(
                PIPE_RADIUS * 1.6,
                -PIPE_RADIUS,
                PIPE_RADIUS,
                PIPE_RADIUS * 0.6,
                collar,
                0.0,
            ),
            lights: [light(Vec3::ONE), light(Vec3::new(1.0, 0.6, 0.8))],
            mesh: Mesh::default(),
        };
        pipes.connect(sites);
        pipes.mesh
    }

    /// Kruskal's algorithm on angular distance over the pipes that can be
    /// built gives a minimum spanning forest. Long pipes and ones that would
    /// cross a crater are never candidates, so skipping them cannot split
    /// a group that another pipe could still join
    fn connect(&mut self, sites: &[Site]) {
        let nodes: Vec<(Vec3, Kind)> = sites
            .iter()
            .filter(|s| s.kind.piped())
            .map(|s| (s.dir, s.kind))
            .collect();
        if nodes.len() < 2 {
            return;
        }

        let mut edges: Vec<(f32, usize, usize)> = Vec::new();
        for i in 0..nodes.len() {
            for j in i + 1..nodes.len() {
                let d = angle_between(nodes[i].0, nodes[j].0);
                let limit = if nodes[i].1 == Kind::Hub && nodes[j].1 == Kind::Hub {
                    HUB_PIPE_ANGLE
                } else {
                    MAX_PIPE_ANGLE
                };
                if d <= limit {
                    edges.push((d, i, j));
                }
            }
        }
        edges.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut group: Vec<usize> = (0..nodes.len()).collect();
        for (_, i, j) in edges {
            let (gi, gj) = (Self::root(&mut group, i), Self::root(&mut group, j));
            if gi == gj {
                continue;
            }
            let (a, b) = (nodes[i].0, nodes[j].0);
            let Some(path) = self.clear_path(a, b, 0.0) else {
                continue;
            };
            group[gi] = gj;
            self.tube(&path);
            if nodes[i].1.is_hero() || nodes[j].1.is_hero() {
                for side in [-2.5, 2.5] {
                    if let Some(path) = self.clear_path(a, b, side * PIPE_RADIUS) {
                        self.tube(&path);
                    }
                }
            }
        }
    }

    /// One pipe along `path`, with collars and small white and pink fairy
    /// lights between them, like reference 34
    fn tube(&mut self, path: &[(Vec3, Vec3)]) {
        let points: Vec<Vec3> = path.iter().map(|p| p.1).collect();
        let dirs: Vec<Vec3> = path.iter().map(|p| p.0).collect();
        sweep(
            &mut self.mesh,
            &points,
            &vec![PIPE_RADIUS; points.len()],
            &dirs,
            self.color,
            0.0,
        );

        // Collars and lights take turns every 6 path steps
        for (n, k) in (6..path.len()).step_by(6).enumerate() {
            if k + 6 >= path.len() {
                break;
            }
            let (dir, p) = path[k];
            if n % 2 == 0 {
                let tangent = (path[k + 1].1 - path[k - 1].1).normalize();
                let m =
                    Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, tangent), p);
                self.mesh.append(&self.collar, m);
            } else {
                let m = Mat4::from_translation(p + dir * PIPE_RADIUS);
                self.mesh.append(&self.lights[(n / 2) % 2], m);
            }
        }
    }

    /// The ground path from `a` to `b`, or nothing if it would cross a
    /// crater or other blocked ground
    fn clear_path(&self, a: Vec3, b: Vec3, offset: f32) -> Option<Vec<(Vec3, Vec3)>> {
        let path = self.ground_path(a, b, offset);
        let blocked = path.iter().any(|&(d, _)| self.shape.blocked(d));
        (!blocked).then_some(path)
    }

    /// Points along the great circle from `a` to `b`, lifted to sit on the
    /// ground. `offset` shifts the path sideways by that world distance, for
    /// parallel pipes. Each entry is the direction and the world position
    fn ground_path(&self, a: Vec3, b: Vec3, offset: f32) -> Vec<(Vec3, Vec3)> {
        let theta = angle_between(a, b);
        let steps = ((theta * 4.0 / 0.05) as usize).max(4);
        let side = a.cross(b).normalize_or_zero();
        (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let dir = slerp(a, b, theta, t);
                let dir = (dir + side * offset / self.shape.radius(dir)).normalize();
                let up = self.shape.normal(dir);
                (dir, self.shape.surface(dir) + up * PIPE_RADIUS * 0.5)
            })
            .collect()
    }

    /// The group that node `i` belongs to, for union find
    fn root(group: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while group[i] != i {
            group[i] = group[group[i]];
            i = group[i];
        }
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procgen::asteroid::AsteroidParams;
    use crate::procgen::place::{PropParams, place};
    use crate::procgen::theme::Theme;

    #[test]
    fn pipe_faces_point_outward() {
        let seed = 4;
        let theme = Theme::random(seed);
        let mut shape = AsteroidShape::new(seed, &AsteroidParams::random(seed, theme), theme);
        let sites = place(&mut shape, &PropParams::default(), seed);
        let mesh = Pipes::build(&shape, &sites, Vec3::ONE, Vec3::ONE);
        assert!(!mesh.indices.is_empty());
        let ok = mesh.indices.chunks_exact(3).all(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
            let face = (mesh.positions[b] - mesh.positions[a])
                .cross(mesh.positions[c] - mesh.positions[a]);
            face.length() < 1e-9 || face.dot(mesh.normals[a]) > 0.0
        });
        assert!(ok);
    }
}
