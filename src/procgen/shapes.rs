//! Lathe primitives for props. Every part is a 2D profile spun around +y,
//! so edges can be rounded and color bands can sit anywhere on the profile

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::mesh::Mesh;

/// One profile point. `p` is (radius, height) and `n` is the outward
/// normal in the same plane
#[derive(Clone, Copy)]
struct Point {
    p: Vec2,
    n: Vec2,
}

/// A 2D outline to spin around +y. It is a list of runs. Points inside a
/// run are joined with smooth shading and runs meet at hard creases. Runs
/// walk counterclockwise in the (radius, height) plane so faces point out
pub struct Profile {
    runs: Vec<(Vec<Point>, Vec3, f32)>,
}

impl Profile {
    pub fn new() -> Self {
        Profile { runs: Vec::new() }
    }

    /// A straight segment with its own flat normal
    pub fn line(mut self, a: Vec2, b: Vec2, color: Vec3, emissive: f32) -> Self {
        let d = b - a;
        let n = Vec2::new(d.y, -d.x).normalize_or_zero();
        self.runs
            .push((vec![Point { p: a, n }, Point { p: b, n }], color, emissive));
        self
    }

    /// A circular arc around `center` from angle `a0` to `a1`, with
    /// smooth normals pointing away from the center
    pub fn arc(
        mut self,
        center: Vec2,
        radius: f32,
        a0: f32,
        a1: f32,
        color: Vec3,
        emissive: f32,
    ) -> Self {
        let steps = (((a1 - a0).abs() / (PI / 12.0)).ceil() as usize).max(2);
        let points = (0..=steps)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / steps as f32;
                let n = Vec2::new(a.cos(), a.sin());
                Point {
                    p: center + n * radius,
                    n,
                }
            })
            .collect();
        self.runs.push((points, color, emissive));
        self
    }

    /// Spins the profile into a mesh with `segments` wedges. Faceted
    /// shading gives each wedge one flat normal, for hexagons and gems
    pub fn lathe(&self, segments: u32, faceted: bool) -> Mesh {
        let mut mesh = Mesh::default();
        // Counterclockwise around +y seen from above, so x = cos and
        // z = -sin keeps the winding outward
        let at = |a: f32| Vec3::new(a.cos(), 0.0, -a.sin());
        for (points, color, emissive) in &self.runs {
            for pair in points.windows(2) {
                let [p0, p1] = [pair[0], pair[1]];
                for s in 0..segments {
                    let a0 = TAU * s as f32 / segments as f32;
                    let a1 = TAU * (s + 1) as f32 / segments as f32;
                    let mid = at((a0 + a1) / 2.0);
                    let corner = |pt: Point, a: f32| {
                        let dir = at(a);
                        let pos = dir * pt.p.x + Vec3::Y * pt.p.y;
                        let radial = if faceted { mid } else { dir };
                        let normal = (radial * pt.n.x + Vec3::Y * pt.n.y).normalize_or_zero();
                        (pos, normal)
                    };
                    let quad = [
                        corner(p0, a0),
                        corner(p0, a1),
                        corner(p1, a1),
                        corner(p1, a0),
                    ];
                    let base = mesh.positions.len() as u32;
                    for (pos, normal) in quad {
                        mesh.push_vertex(pos, normal, *color, *emissive);
                    }
                    mesh.indices.extend_from_slice(&[
                        base,
                        base + 1,
                        base + 2,
                        base,
                        base + 2,
                        base + 3,
                    ]);
                }
            }
        }
        mesh
    }
}

/// Number of wedges for round parts
pub const ROUND: u32 = 32;

/// A cylinder from y = `y0` to `y1` whose top edge is rounded with radius
/// `bevel`. The bottom is open since it sits on something
pub fn rounded_cylinder(r: f32, y0: f32, y1: f32, bevel: f32, color: Vec3, emissive: f32) -> Mesh {
    let b = bevel.min(r).min(y1 - y0);
    Profile::new()
        .line(Vec2::new(r, y0), Vec2::new(r, y1 - b), color, emissive)
        .arc(Vec2::new(r - b, y1 - b), b, 0.0, FRAC_PI_2, color, emissive)
        .line(Vec2::new(r - b, y1), Vec2::new(0.0, y1), color, emissive)
        .lathe(ROUND, false)
}

/// A cylinder with rounded top and bottom edges, for parts that float
/// above the ground like tank segments
pub fn capsule_disc(r: f32, y0: f32, y1: f32, bevel: f32, color: Vec3, emissive: f32) -> Mesh {
    let b = bevel.min(r).min((y1 - y0) / 2.0);
    Profile::new()
        .line(Vec2::new(0.0, y0), Vec2::new(r - b, y0), color, emissive)
        .arc(
            Vec2::new(r - b, y0 + b),
            b,
            -FRAC_PI_2,
            0.0,
            color,
            emissive,
        )
        .line(Vec2::new(r, y0 + b), Vec2::new(r, y1 - b), color, emissive)
        .arc(Vec2::new(r - b, y1 - b), b, 0.0, FRAC_PI_2, color, emissive)
        .line(Vec2::new(r - b, y1), Vec2::new(0.0, y1), color, emissive)
        .lathe(ROUND, false)
}

/// A half ellipsoid with base radius `r` and height `h`, sitting at `y`
pub fn dome(r: f32, h: f32, y: f32, color: Vec3, emissive: f32) -> Mesh {
    let steps = 8;
    let points = (0..=steps)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / steps as f32;
            let (s, c) = a.sin_cos();
            // The normal of an ellipse scales by the inverse axes
            Point {
                p: Vec2::new(r * c, y + h * s),
                n: Vec2::new(c / r, s / h).normalize(),
            }
        })
        .collect();
    Profile {
        runs: vec![(points, color, emissive)],
    }
    .lathe(ROUND, false)
}

/// A ring with major radius `big` and tube radius `small`, centered at `y`
pub fn torus(big: f32, small: f32, y: f32, color: Vec3, emissive: f32) -> Mesh {
    Profile::new()
        .arc(Vec2::new(big, y), small, -PI, PI, color, emissive)
        .lathe(ROUND, false)
}

/// A cone that opens from radius `r0` at `y0` to `r1` at `y1`, with its
/// lip rolled over and a glowing disc inside
pub fn funnel(r0: f32, r1: f32, y0: f32, y1: f32, color: Vec3, glow: Vec3) -> Mesh {
    let lip = 0.06 * r1;
    let mut mesh = Profile::new()
        .line(Vec2::new(r0, y0), Vec2::new(r1, y1), color, 0.0)
        .arc(Vec2::new(r1 - lip, y1), lip, 0.0, PI, color, 0.0)
        .line(
            Vec2::new(r1 - 2.0 * lip, y1),
            Vec2::new(r0 * 0.8, y0 + 0.2 * (y1 - y0)),
            color,
            0.0,
        )
        .lathe(ROUND, false);
    // The glowing core sits deep inside the funnel
    mesh.append(
        &Profile::new()
            .line(
                Vec2::new(r0 * 0.85, y0 + 0.25 * (y1 - y0)),
                Vec2::new(0.0, y0 + 0.25 * (y1 - y0)),
                glow,
                3.0,
            )
            .lathe(ROUND, false),
        Mat4::IDENTITY,
    );
    mesh
}

/// A flat hexagon slab with a corner on +x
pub fn hex_prism(r: f32, y0: f32, y1: f32, color: Vec3, emissive: f32) -> Mesh {
    prism(6, r, y0, y1, color, emissive)
}

/// A closed prism with `sides` flat sides and circumradius `r`. Four sides
/// make a box
pub fn prism(sides: u32, r: f32, y0: f32, y1: f32, color: Vec3, emissive: f32) -> Mesh {
    Profile::new()
        .line(Vec2::new(0.0, y0), Vec2::new(r, y0), color, emissive)
        .line(Vec2::new(r, y0), Vec2::new(r, y1), color, emissive)
        .line(Vec2::new(r, y1), Vec2::new(0.0, y1), color, emissive)
        .lathe(sides, true)
}

/// A ball of radius `r` centered at height `y`
pub fn ball(r: f32, y: f32, color: Vec3, emissive: f32) -> Mesh {
    capsule_disc(r, y - r, y + r, r, color, emissive)
}

/// A low poly gem made of two cones
pub fn gem(r: f32, h: f32, color: Vec3, emissive: f32) -> Mesh {
    Profile::new()
        .line(
            Vec2::new(0.0, -0.3 * h),
            Vec2::new(r, 0.2 * h),
            color,
            emissive,
        )
        .line(Vec2::new(r, 0.2 * h), Vec2::new(0.0, h), color, emissive)
        .lathe(5, true)
}

/// `count` short glowing dashes in a ring of radius `big` at height `y`
pub fn dashes(big: f32, y: f32, count: u32, size: f32, color: Vec3, emissive: f32) -> Mesh {
    let dash = capsule_disc(size, -size * 0.4, size * 0.4, size * 0.4, color, emissive);
    let mut mesh = Mesh::default();
    for i in 0..count {
        let a = TAU * (i as f32 + 0.5) / count as f32;
        let pos = Vec3::new(big * a.cos(), y, -big * a.sin());
        // Each dash is a squashed puck stretched along the ring
        let m = Mat4::from_translation(pos)
            * Mat4::from_quat(Quat::from_rotation_y(a))
            * Mat4::from_scale(Vec3::new(0.6, 1.0, 1.6));
        mesh.append(&dash, m);
    }
    mesh
}

/// `count` small rounded windows in a ring on the side of a cylinder of
/// radius `r`, centered at height `y`. `w` and `h` are half the width and
/// height of each window
pub fn windows(r: f32, y: f32, count: u32, w: f32, h: f32, color: Vec3, emissive: f32) -> Mesh {
    let pane = capsule_disc(1.0, -0.5, 0.5, 0.5, color, emissive);
    let mut mesh = Mesh::default();
    for i in 0..count {
        let a = TAU * (i as f32 + 0.5) / count as f32;
        // The pane axis turns from +y to the outward direction. Its flat
        // face then spans height along local x and the ring along local z
        let m = Mat4::from_translation(Vec3::new(r * a.cos(), y, -r * a.sin()))
            * Mat4::from_quat(Quat::from_rotation_y(a) * Quat::from_rotation_z(-FRAC_PI_2))
            * Mat4::from_scale(Vec3::new(h, 0.04, w));
        mesh.append(&pane, m);
    }
    mesh
}

/// A tube along `points` whose radius at each point is `radii`. `side`
/// is any direction not along the path, used to orient the ring of
/// vertices. Ends are open
pub fn sweep(
    mesh: &mut Mesh,
    points: &[Vec3],
    radii: &[f32],
    side: &[Vec3],
    color: Vec3,
    emissive: f32,
) {
    const SIDES: u32 = 8;
    let base = mesh.positions.len() as u32;
    for i in 0..points.len() {
        let prev = points[i.saturating_sub(1)];
        let next = points[(i + 1).min(points.len() - 1)];
        let tangent = (next - prev).normalize();
        let s = tangent.cross(side[i]).normalize();
        let up = s.cross(tangent);
        for k in 0..SIDES {
            let a = TAU * k as f32 / SIDES as f32;
            let n = up * a.cos() + s * a.sin();
            mesh.push_vertex(points[i] + n * radii[i], n, color, emissive);
        }
    }
    for i in 0..points.len() as u32 - 1 {
        for k in 0..SIDES {
            let k1 = (k + 1) % SIDES;
            let a = base + i * SIDES + k;
            let b = base + i * SIDES + k1;
            let c = base + (i + 1) * SIDES + k1;
            let d = base + (i + 1) * SIDES + k;
            mesh.indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every triangle's winding should agree with its vertex normals
    fn faces_point_out(mesh: &Mesh) -> bool {
        mesh.indices.chunks_exact(3).all(|tri| {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| i as usize);
            let face = (mesh.positions[b] - mesh.positions[a])
                .cross(mesh.positions[c] - mesh.positions[a]);
            // Degenerate triangles at the axis have no face normal
            face.length() < 1e-6
                || face.dot(mesh.normals[a] + mesh.normals[b] + mesh.normals[c]) > 0.0
        })
    }

    #[test]
    fn lathe_faces_point_outward() {
        let c = Vec3::ONE;
        assert!(faces_point_out(&rounded_cylinder(
            1.0, 0.0, 1.0, 0.2, c, 0.0
        )));
        assert!(faces_point_out(&capsule_disc(1.0, 0.0, 1.0, 0.2, c, 0.0)));
        assert!(faces_point_out(&dome(1.0, 0.6, 0.0, c, 0.0)));
        assert!(faces_point_out(&torus(1.0, 0.2, 0.0, c, 0.0)));
        assert!(faces_point_out(&hex_prism(1.0, 0.0, 0.1, c, 0.0)));
        assert!(faces_point_out(&gem(1.0, 1.0, c, 0.0)));
        assert!(faces_point_out(&funnel(0.3, 0.8, 0.0, 1.0, c, c)));
        assert!(faces_point_out(&prism(4, 1.0, 0.0, 1.0, c, 0.0)));
        assert!(faces_point_out(&windows(1.0, 0.5, 6, 0.1, 0.1, c, 0.0)));
    }
}
