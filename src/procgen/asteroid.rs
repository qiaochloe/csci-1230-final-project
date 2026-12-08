use std::collections::HashMap;
use std::f32::consts::TAU;

use glam::Vec3;

mod paint;

use super::mesh::Mesh;
use super::noise::{Rng, fbm};
use super::smooth::{smax, smin, smoothstep};
use super::sphere::random_dir;
use super::theme::Theme;
use paint::{ROCK_COLORS, RockColor};

/// Rough radius of the asteroid in world units. Lobe sizes are relative
/// to this
const SCALE: f32 = 4.0;

/// Icosphere subdivision level. Level 6 has 40962 vertices, enough for
/// steep crater walls without jagged edges
const SUBDIVISIONS: u32 = 6;

/// Blend width where a shelf plane cuts a lobe. Small keeps the edge hard
const SHELF_BLEND: f32 = 0.03;

/// Width of a terrace riser in cosine units. Small keeps the step sharp
const TERRACE_RISER: f32 = 0.03;

/// Width of the crust edge in noise units. Small keeps the step hard
const CRUST_EDGE: f32 = 0.02;

/// Where a crater's flat floor ends, in units of the crater radius
const CRATER_FLOOR: f32 = 0.85;

/// How far past its radius a crater levels the terrace and keeps props off
const CRATER_REACH: f32 = 1.35;

/// Half the thickness of the crust brim, relative to the asteroid radius
const BRIM_HALF: f32 = 0.05;

/// A sphere that contains the origin, so every ray from the origin hits
/// it exactly once
struct Lobe {
    center: Vec3,
    radius: f32,
    /// Optional flat cut across the tip, as a plane `dot(p, axis) = height`
    shelf: Option<f32>,
}

/// Steps that drop the surface down toward a lobe tip, like shell layers
struct Terrace {
    axis: Vec3,
    /// Cosine from `axis` where the first step starts
    start: f32,
    /// Cosine between steps
    spacing: f32,
    /// How far each step drops
    depth: f32,
    count: u32,
}

/// A deep round tube with a raised rim
struct Crater {
    spot: Spot,
    depth: f32,
    /// Unit direction along the surface the tube leans toward. The rim is
    /// taller on that side and the floor deeper on the other, so the tube
    /// reads as coming out the side of a lobe
    tilt: Vec3,
    /// How strong the lean is, from 0 to about 1
    lean: f32,
}

/// A raised flat face with hard edges, like a block pushed out of the rock
struct Slab {
    spot: Spot,
    /// Distance from the origin to the flat face, before `SCALE`
    height: f32,
}

/// Ground taken by a building. It darkens the rock in a ring around the
/// base, and a hub also flattens the ground into a level pad
struct Pad {
    spot: Spot,
    /// Plane `dot(p, n) = d` in world units that the ground is flattened to
    plane: Option<(Vec3, f32)>,
}

/// A round area on the surface with an angular radius in radians. Used
/// for painted spots, resource patches, knobs, craters, slabs and pads
struct Spot {
    dir: Vec3,
    angle: f32,
}

impl Spot {
    /// Angle from the center in units of the spot radius. Below 1 is inside
    fn x(&self, dir: Vec3) -> f32 {
        dir.dot(self.dir).clamp(-1.0, 1.0).acos() / self.angle
    }
}

/// Shape controls shown in the sidebar. `random` rolls them from the seed,
/// and the seed also picks positions, small size jitter, and the rock color
#[derive(Clone, Copy, PartialEq)]
pub struct AsteroidParams {
    pub lobes: u32,
    /// Blend width of the smooth max between lobes. Bigger is a softer crease
    pub lobe_blend: f32,
    /// Target ratio of the long axis to the short axis
    pub elongation: f32,
    /// Cut the tip of one lobe flat
    pub shelf: bool,
    /// Number of terrace steps. 0 turns terracing off
    pub terrace_steps: u32,
    pub terrace_depth: f32,
    pub craters: u32,
    /// Angular radius of a crater in radians
    pub crater_size: f32,
    pub crater_depth: f32,
    /// Painted dark circles with no geometry
    pub spots: u32,
    /// Half buried spheres on the surface
    pub knobs: u32,
    /// A raised flat block with hard edges on one lobe
    pub slab: bool,
    /// Thickness of the outer crust. 0 turns the crust off
    pub crust: f32,
    /// Roughly the fraction of the surface where the core shows through
    pub crust_holes: f32,
    /// The core glows like lava instead of dark rock
    pub lava: bool,
    /// How far a flat crust brim sticks out past the body. 0 turns it off
    pub brim: f32,
    pub noise: f32,
}

impl AsteroidParams {
    /// Values rolled from `seed`, in the ranges seen in the references.
    /// Fiery themes get a lava core
    pub fn random(seed: u64, theme: Theme) -> Self {
        let mut rng = Rng::new(seed ^ 0x5EED_5EED_5EED_5EED);
        let lobes = rng.int(2, 4);
        // Usually 1 to 3 craters and sometimes up to 5
        let craters = if rng.int(0, 4) == 0 {
            rng.int(4, 5)
        } else {
            rng.int(1, 3)
        };
        let spots = rng.int(10, 20);
        let terrace_steps = if rng.int(0, 9) < 4 { 0 } else { rng.int(1, 3) };
        let shelf = rng.int(0, 1) == 1;
        // A quarter of seeds get a slab, from its own stream
        let slab = Rng::new(seed ^ 0x51AB_51AB).next_f32() < 0.25;
        // Half the seeds get a crust. Only fiery seeds have a lava core, and
        // they always get a crust to show it through. Knobs only go on bare
        // rock
        let fiery = theme == Theme::Fiery;
        let has_crust = rng.int(0, 1) == 1 || fiery;
        let lava = fiery;
        let knobs = if !has_crust && rng.int(0, 2) == 0 {
            rng.int(6, 14)
        } else {
            0
        };
        // A third of crusts get a brim. It draws from its own stream so the
        // other rolls stay the same
        let mut brim_rng = Rng::new(seed ^ 0xB121_B121);
        let brim = if has_crust && brim_rng.next_f32() < 1.0 / 3.0 {
            brim_rng.range(0.12, 0.2)
        } else {
            0.0
        };
        AsteroidParams {
            lobes,
            lobe_blend: rng.range(0.15, 0.3),
            elongation: rng.range(1.3, 1.5),
            shelf,
            slab,
            terrace_steps,
            terrace_depth: rng.range(0.07, 0.1),
            craters,
            crater_size: rng.range(0.25, 0.38),
            crater_depth: rng.range(0.15, 0.22),
            spots,
            knobs,
            crust: if has_crust { rng.range(0.06, 0.1) } else { 0.0 },
            crust_holes: rng.range(0.25, 0.45),
            lava,
            brim,
            noise: rng.range(0.005, 0.01),
        }
    }
}

impl Default for AsteroidParams {
    fn default() -> Self {
        AsteroidParams {
            lobes: 3,
            lobe_blend: 0.2,
            elongation: 1.5,
            shelf: false,
            slab: false,
            terrace_steps: 2,
            terrace_depth: 0.08,
            craters: 2,
            crater_size: 0.3,
            crater_depth: 0.18,
            spots: 15,
            knobs: 0,
            crust: 0.0,
            crust_holes: 0.35,
            lava: false,
            brim: 0.0,
            noise: 0.008,
        }
    }
}

/// The asteroid surface for one seed. Every direction from the origin hits
/// the surface exactly once, at `radius(dir)`
pub struct AsteroidShape {
    params: AsteroidParams,
    noise_seed: u32,
    lobes: Vec<Lobe>,
    /// The lobes are stretched by `stretch` along `long_axis` so the long
    /// axis reaches the target elongation
    long_axis: Vec3,
    stretch: f32,
    /// Normal of the plane the brim lies in. The plane holds the long axis
    brim_axis: Vec3,
    terrace: Option<Terrace>,
    slab: Option<Slab>,
    craters: Vec<Crater>,
    spots: Vec<Spot>,
    knobs: Vec<Spot>,
    /// Resource patches painted in a darker tone, added during placement
    patches: Vec<Spot>,
    /// Building footprints, added after placement
    pads: Vec<Pad>,
    color: RockColor,
    /// Brightness factor per lobe so the lobes read apart
    lobe_tones: Vec<f32>,
}

impl AsteroidShape {
    pub fn new(seed: u64, params: &AsteroidParams, theme: Theme) -> Self {
        // Each feature draws from its own stream so moving one slider does
        // not reshuffle the others
        let stream = |k: u64| Rng::new(seed ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut shape = AsteroidShape {
            params: *params,
            noise_seed: 0,
            lobes: Vec::new(),
            long_axis: Vec3::X,
            stretch: 1.0,
            brim_axis: Vec3::Y,
            terrace: None,
            slab: None,
            craters: Vec::new(),
            spots: Vec::new(),
            knobs: Vec::new(),
            patches: Vec::new(),
            pads: Vec::new(),
            color: ROCK_COLORS[0],
            lobe_tones: Vec::new(),
        };
        shape.add_lobes(&mut stream(1));
        if params.shelf {
            shape.add_shelf(&mut stream(2));
        }
        shape.fit_stretch(&mut stream(8));
        shape.add_terrace(&mut stream(3));
        shape.add_craters(&mut stream(4));
        shape.add_spots(&mut stream(5));
        shape.pick_color(theme, &mut stream(6));
        let mut rng = stream(10);
        shape.lobe_tones = (0..shape.lobes.len())
            .map(|_| rng.range(0.88, 1.1))
            .collect();
        if params.slab {
            shape.add_slab(&mut stream(9));
        }
        shape.add_knobs(&mut stream(7));
        shape
    }

    /// The first lobe sits near the origin and the second points roughly
    /// opposite it for a long axis. Later lobes are smaller and point
    /// away from the others, so the silhouette reads as a bean or peanut.
    /// The long axis points along the first lobe until `fit_stretch`
    fn add_lobes(&mut self, rng: &mut Rng) {
        let first_dir = random_dir(rng);
        self.long_axis = first_dir;
        self.lobes.push(Lobe {
            center: first_dir * rng.range(0.15, 0.3),
            radius: rng.range(0.85, 1.0),
            shelf: None,
        });
        for i in 1..self.params.lobes.max(1) {
            let mut dir = random_dir(rng);
            for _ in 0..20 {
                if self
                    .lobes
                    .iter()
                    .all(|l| l.center.normalize().dot(dir) < 0.3)
                {
                    break;
                }
                dir = random_dir(rng);
            }
            let (dist, radius) = if i == 1 {
                dir = (dir * 0.4 - first_dir).normalize();
                (rng.range(0.5, 0.7), rng.range(0.6, 0.8))
            } else {
                (rng.range(0.45, 0.6), rng.range(0.5, 0.7))
            };
            self.lobes.push(Lobe {
                center: dir * dist,
                radius: radius.max(dist + 0.12),
                shelf: None,
            });
        }
    }

    /// Cuts the tip of the second lobe flat
    fn add_shelf(&mut self, rng: &mut Rng) {
        let i = 1.min(self.lobes.len() - 1);
        let lobe = &mut self.lobes[i];
        let dist = lobe.center.length();
        lobe.shelf = Some(dist + lobe.radius * rng.range(0.55, 0.75));
    }

    /// Stretches along the line between the first two lobes until the long
    /// axis is `elongation` times the average width. Also turns the brim
    /// plane to a random angle around the long axis
    fn fit_stretch(&mut self, rng: &mut Rng) {
        if let Some(l) = self.lobes.get(1) {
            self.long_axis = (l.center - self.lobes[0].center).normalize();
        }
        let axis = self.long_axis;
        let r = |d: Vec3| Lobe::union_radius(&self.lobes, self.params.lobe_blend, d);
        let length = r(axis) + r(-axis);
        let (t1, t2) = axis.any_orthonormal_pair();
        let width = (0..8)
            .map(|k| {
                let a = k as f32 * TAU / 16.0;
                let d = t1 * a.cos() + t2 * a.sin();
                r(d) + r(-d)
            })
            .sum::<f32>()
            / 8.0;
        self.stretch = (self.params.elongation * width / length).clamp(1.0, 1.6);
        let a = rng.range(0.0, TAU);
        self.brim_axis = t1 * a.cos() + t2 * a.sin();
    }

    /// Steps the last lobe down toward its tip
    fn add_terrace(&mut self, rng: &mut Rng) {
        self.terrace = (self.params.terrace_steps > 0).then(|| Terrace {
            axis: self.lobe_dir(self.lobes.len() - 1),
            start: rng.range(0.2, 0.5),
            spacing: rng.range(0.15, 0.25),
            depth: self.params.terrace_depth,
            count: self.params.terrace_steps,
        });
    }

    /// Craters sit on the side or end of a lobe, sometimes in pairs
    fn add_craters(&mut self, rng: &mut Rng) {
        let count = self.params.craters as usize;
        while self.craters.len() < count {
            let (dir, out) = self.random_lobe_point(rng);
            let angle = self.params.crater_size * rng.range(0.85, 1.15);
            let depth = self.params.crater_depth * rng.range(0.85, 1.15);
            // The tube leans the way the lobe surface faces
            let tilt = (out - dir * out.dot(dir)).normalize_or_zero();
            let lean = rng.range(0.3, 0.8);
            self.craters.push(Crater {
                spot: Spot { dir, angle },
                depth,
                tilt,
                lean,
            });

            if self.craters.len() < count && rng.next_f32() < 0.5 {
                let (t1, t2) = dir.any_orthonormal_pair();
                let a = rng.range(0.0, TAU);
                let side = t1 * a.cos() + t2 * a.sin();
                let small = angle * rng.range(0.6, 0.85);
                let gap = (angle + small) * 1.3;
                self.craters.push(Crater {
                    spot: Spot {
                        dir: (dir * gap.cos() + side * gap.sin()).normalize(),
                        angle: small,
                    },
                    depth: depth * 0.8,
                    tilt,
                    lean,
                });
            }
        }
    }

    /// Painted spots, mostly small with a few bigger blotches
    fn add_spots(&mut self, rng: &mut Rng) {
        self.spots = (0..self.params.spots)
            .map(|_| Spot {
                dir: random_dir(rng),
                angle: if rng.next_f32() < 0.75 {
                    rng.range(0.02, 0.05)
                } else {
                    rng.range(0.06, 0.1)
                },
            })
            .collect();
    }

    /// A raised slab on the side of a lobe
    fn add_slab(&mut self, rng: &mut Rng) {
        let (dir, _) = self.random_lobe_point(rng);
        let angle = rng.range(0.3, 0.45);
        self.slab = Some(Slab {
            spot: Spot { dir, angle },
            height: self.body_radius(dir) + rng.range(0.08, 0.14),
        });
    }

    /// Knobs stay out of craters and do not overlap each other
    fn add_knobs(&mut self, rng: &mut Rng) {
        let count = self.params.knobs as usize;
        for _ in 0..count * 10 {
            if self.knobs.len() >= count {
                break;
            }
            let knob = Spot {
                dir: random_dir(rng),
                angle: rng.range(0.08, 0.14),
            };
            let free = self.knobs.iter().all(|k| {
                k.dir.dot(knob.dir).clamp(-1.0, 1.0).acos() > (k.angle + knob.angle) * 1.5
            });
            if free && !self.in_crater(knob.dir) {
                self.knobs.push(knob);
            }
        }
    }

    /// Unit direction through the center of lobe `i` after the stretch
    fn lobe_dir(&self, i: usize) -> Vec3 {
        self.stretch_dir(self.lobes[i].center)
    }

    /// Direction of point `p` after stretching it along the long axis
    fn stretch_dir(&self, p: Vec3) -> Vec3 {
        (p + self.long_axis * (self.stretch - 1.0) * p.dot(self.long_axis)).normalize()
    }

    /// Undoes the stretch along the long axis, without normalizing
    fn unstretch(&self, dir: Vec3) -> Vec3 {
        dir + self.long_axis * (1.0 / self.stretch - 1.0) * dir.dot(self.long_axis)
    }

    /// A point on the outer half of a random lobe. Returns its stretched
    /// direction and the direction it faces out of the lobe
    fn random_lobe_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
        let lobe = &self.lobes[rng.below(self.lobes.len())];
        let mut out = random_dir(rng);
        if out.dot(lobe.center.normalize_or_zero()) < 0.0 {
            out = -out;
        }
        (self.stretch_dir(lobe.center + out * lobe.radius), out)
    }

    /// Lobe surface along `dir` after the stretch. A point `t * dir` on the
    /// stretched surface comes from the unstretched point along
    /// `q = dir` with the long axis part divided by `stretch`, so the hit
    /// is the unstretched radius along `q` divided by `|q|`
    fn body_radius(&self, dir: Vec3) -> f32 {
        let q = self.unstretch(dir);
        let len = q.length();
        Lobe::union_radius(&self.lobes, self.params.lobe_blend, q / len) / len
    }

    /// 1 where the crust covers the core and 0 in its holes, with a hard
    /// edge. Low frequency noise keeps the hole outlines wavy and blobby
    fn crust_mask(&self, dir: Vec3) -> f32 {
        if self.params.crust <= 0.0 {
            return 0.0;
        }
        let n = self.crust_noise(dir);
        smoothstep(-CRUST_EDGE, CRUST_EDGE, n)
    }

    /// Noise that sets the crust holes, shifted so the hole edge is at 0
    fn crust_noise(&self, dir: Vec3) -> f32 {
        let threshold = (self.params.crust_holes - 0.5) * 0.8;
        fbm(dir * 1.3, 2, self.noise_seed.wrapping_add(17)) - threshold
    }

    /// Distance from the origin to the surface along `dir`
    pub fn radius(&self, dir: Vec3) -> f32 {
        let dir = dir.normalize();
        let mut r = self.body_radius(dir);

        // The slab face is a plane, so along `dir` it sits at height / cos.
        // A steep mask at the edge makes hard walls
        if let Some(slab) = &self.slab {
            let cos = dir.dot(slab.spot.dir);
            let x = slab.spot.x(dir);
            let mask = 1.0 - smoothstep(0.96, 1.0, x);
            if mask > 0.0 {
                r += (slab.height / cos.max(0.1) - r).max(0.0) * mask;
            }
        }

        // Knobs are half buried spheres with a crisp crease at the base
        for knob in &self.knobs {
            let x = knob.x(dir);
            if x < 1.0 {
                r += knob.angle * (1.0 - x * x).sqrt();
            }
        }

        // The crust sits a small offset above the core
        let body = r;
        r += self.params.crust * self.crust_mask(dir);

        // The brim is a flat slab of crust through the long axis. Along
        // `dir` the slab ends at `BRIM_HALF / cos`, and the brim edge
        // follows the body outline a fixed distance out
        if self.params.brim > 0.0 {
            let cos = dir.dot(self.brim_axis).abs().max(1e-4);
            let edge = body + self.params.crust + self.params.brim;
            r = r.max(edge.min(BRIM_HALF / cos));
        }

        // A crater out past its rim takes the terrace height at the crater
        // center, so it stays level and cuts through any step it sits on.
        // The steep smoothstep makes a near vertical wall and the Gaussian
        // makes a thick raised rim
        let mut terrace = self.terrace_drop(dir);
        for crater in &self.craters {
            let x = crater.x(dir);
            let floor = 1.0 - smoothstep(CRATER_FLOOR, 1.0, x);
            let rim = (-((x - 1.1) / 0.18).powi(2)).exp();
            let level = 1.0 - smoothstep(CRATER_REACH, 1.6, x);
            terrace += (self.terrace_drop(crater.spot.dir) - terrace) * level;
            let t = crater.side(dir) * crater.lean;
            r += crater.depth * (0.7 * rim * (1.0 + t) - floor * (1.0 - 0.3 * t));
        }
        r -= terrace;

        // Only enough noise to break perfect symmetry
        r += self.params.noise * fbm(dir * 2.0, 3, self.noise_seed);

        let mut r = SCALE * r;
        // Hubs sit on a level pad that blends out just past their footprint
        for pad in &self.pads {
            if let Some((n, d)) = pad.plane {
                let w = 1.0 - smoothstep(0.9, 1.6, pad.spot.x(dir));
                let cos = dir.dot(n);
                if w > 0.0 && cos > 0.1 {
                    r += (d / cos - r) * w;
                }
            }
        }
        r
    }

    /// How far the terrace steps drop the surface along `dir`
    fn terrace_drop(&self, dir: Vec3) -> f32 {
        let Some(terrace) = &self.terrace else {
            return 0.0;
        };
        let c = dir.dot(terrace.axis);
        (0..terrace.count)
            .map(|k| {
                let edge = terrace.start + k as f32 * terrace.spacing;
                terrace.depth * smoothstep(edge, edge + TERRACE_RISER, c)
            })
            .sum()
    }

    /// Surface point along `dir`
    pub fn surface(&self, dir: Vec3) -> Vec3 {
        let dir = dir.normalize();
        dir * self.radius(dir)
    }

    /// Outward surface normal along `dir`, from finite differences of
    /// `radius`
    pub fn normal(&self, dir: Vec3) -> Vec3 {
        let dir = dir.normalize();
        let (t1, t2) = dir.any_orthonormal_pair();
        let eps = 1e-3;
        let p0 = self.surface(dir);
        let p1 = self.surface(dir + t1 * eps);
        let p2 = self.surface(dir + t2 * eps);
        let n = (p1 - p0).cross(p2 - p0).normalize();
        if n.dot(dir) < 0.0 { -n } else { n }
    }

    /// Whether `dir` falls inside a crater or on its rim
    pub fn in_crater(&self, dir: Vec3) -> bool {
        self.craters.iter().any(|c| c.x(dir) < CRATER_REACH)
    }

    /// Whether buildings, gems and pipes should stay off `dir`. That is
    /// craters and their rims, knobs, the step at the edge of a crust hole,
    /// the brim, and lava
    pub fn blocked(&self, dir: Vec3) -> bool {
        let dir = dir.normalize();
        self.in_crater(dir)
            || self.knobs.iter().any(|k| k.x(dir) < 1.3)
            || (self.params.crust > 0.0 && self.crust_noise(dir).abs() < 0.05)
            || self.brim_amount(dir) > 0.0
            || self.on_lava(dir)
    }

    /// Whether the crust holes show a lava core
    fn has_lava(&self) -> bool {
        self.params.lava && self.params.crust > 0.0
    }

    /// Whether `dir` falls in a crust hole that shows a lava core
    fn on_lava(&self, dir: Vec3) -> bool {
        self.has_lava() && self.crust_noise(dir) < 0.0 && self.brim_amount(dir) <= 0.5
    }

    /// Above 0 near the brim, reaching 1 on the slab itself
    fn brim_amount(&self, dir: Vec3) -> f32 {
        1.0 - smoothstep(1.0, 2.0, self.brim_x(dir))
    }

    /// Distance from the brim plane in brim half thicknesses. Infinite
    /// when there is no brim
    fn brim_x(&self, dir: Vec3) -> f32 {
        if self.params.brim <= 0.0 {
            return f32::INFINITY;
        }
        dir.dot(self.brim_axis).abs() * self.radius(dir) / SCALE / BRIM_HALF
    }

    /// Center and flat floor angular radius of every crater, largest first
    pub fn craters(&self) -> Vec<(Vec3, f32)> {
        let mut craters: Vec<(Vec3, f32)> = self
            .craters
            .iter()
            .map(|c| (c.spot.dir, c.spot.angle * CRATER_FLOOR))
            .collect();
        craters.sort_by(|a, b| b.1.total_cmp(&a.1));
        craters
    }

    /// Marks ground taken by a building of angular radius `angle`. A level
    /// pad also flattens the ground under it to the plane through its
    /// center. Add every pad before reading `radius` again, since a pad
    /// changes the surface the next one measures
    pub fn add_pads(&mut self, pads: &[(Vec3, f32, bool)]) {
        let new: Vec<Pad> = pads
            .iter()
            .map(|&(dir, angle, level)| {
                let dir = dir.normalize();
                let plane = level.then(|| {
                    let n = self.normal(dir);
                    (n, self.surface(dir).dot(n))
                });
                Pad {
                    spot: Spot { dir, angle },
                    plane,
                }
            })
            .collect();
        self.pads.extend(new);
    }

    /// Outward directions through each lobe center, most protruding first
    pub fn lobe_tips(&self) -> Vec<Vec3> {
        let mut tips: Vec<Vec3> = (0..self.lobes.len())
            .filter(|&i| self.lobes[i].center.length() > 1e-3)
            .map(|i| self.lobe_dir(i))
            .collect();
        tips.sort_by(|a, b| self.radius(*b).total_cmp(&self.radius(*a)));
        tips
    }

    /// Paints a round resource patch of angular radius `angle` around `dir`
    pub fn add_patch(&mut self, dir: Vec3, angle: f32) {
        self.patches.push(Spot {
            dir: dir.normalize(),
            angle,
        });
    }

    /// Displaced icosphere with smooth normals and vertex colors
    pub fn build_mesh(&self) -> Mesh {
        let (dirs, indices) = Self::icosphere(SUBDIVISIONS);
        let positions = Self::par_map(&dirs, |d| self.surface(d));

        // Normals are the area weighted sum of the face normals around each
        // vertex. The unnormalized cross product is already area weighted
        let mut normals = vec![Vec3::ZERO; positions.len()];
        for tri in indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| i as usize);
            let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
            normals[a] += face;
            normals[b] += face;
            normals[c] += face;
        }

        let paints = Self::par_map(&dirs, |d| self.paint(d));
        let mut mesh = Mesh::default();
        for (i, p) in paints.into_iter().enumerate() {
            mesh.push_painted_vertex(
                positions[i],
                normals[i].normalize(),
                p.under,
                p.paint,
                p.mask,
                p.emissive,
            );
        }
        mesh.indices = indices;
        mesh
    }

    /// Maps `f` over `dirs` on every core, keeping the order
    fn par_map<T: Send>(dirs: &[Vec3], f: impl Fn(Vec3) -> T + Sync) -> Vec<T> {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunk = dirs.len().div_ceil(threads).max(1);
        std::thread::scope(|s| {
            let handles: Vec<_> = dirs
                .chunks(chunk)
                .map(|part| s.spawn(|| part.iter().map(|&d| f(d)).collect::<Vec<T>>()))
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        })
    }

    /// Unit icosphere as directions and counterclockwise triangle indices
    fn icosphere(subdivisions: u32) -> (Vec<Vec3>, Vec<u32>) {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let mut verts: Vec<Vec3> = [
            (-1.0, t, 0.0),
            (1.0, t, 0.0),
            (-1.0, -t, 0.0),
            (1.0, -t, 0.0),
            (0.0, -1.0, t),
            (0.0, 1.0, t),
            (0.0, -1.0, -t),
            (0.0, 1.0, -t),
            (t, 0.0, -1.0),
            (t, 0.0, 1.0),
            (-t, 0.0, -1.0),
            (-t, 0.0, 1.0),
        ]
        .iter()
        .map(|&(x, y, z)| Vec3::new(x, y, z).normalize())
        .collect();

        #[rustfmt::skip]
        let mut indices: Vec<u32> = vec![
            0, 11, 5,   0, 5, 1,    0, 1, 7,    0, 7, 10,   0, 10, 11,
            1, 5, 9,    5, 11, 4,   11, 10, 2,  10, 7, 6,   7, 1, 8,
            3, 9, 4,    3, 4, 2,    3, 2, 6,    3, 6, 8,    3, 8, 9,
            4, 9, 5,    2, 4, 11,   6, 2, 10,   8, 6, 7,    9, 8, 1,
        ];

        for _ in 0..subdivisions {
            // Each edge is split once, shared by the two triangles beside it
            let mut midpoints: HashMap<(u32, u32), u32> = HashMap::new();
            let mut midpoint = |a: u32, b: u32, verts: &mut Vec<Vec3>| {
                *midpoints.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    verts.push(((verts[a as usize] + verts[b as usize]) / 2.0).normalize());
                    verts.len() as u32 - 1
                })
            };

            let mut next = Vec::with_capacity(indices.len() * 4);
            for tri in indices.chunks_exact(3) {
                let (a, b, c) = (tri[0], tri[1], tri[2]);
                let ab = midpoint(a, b, &mut verts);
                let bc = midpoint(b, c, &mut verts);
                let ca = midpoint(c, a, &mut verts);
                next.extend_from_slice(&[a, ab, ca, b, bc, ab, c, ca, bc, ab, bc, ca]);
            }
            indices = next;
        }

        (verts, indices)
    }
}

impl Lobe {
    /// Smooth max of the lobe hits along the unit ray `dir`, before the
    /// stretch
    fn union_radius(lobes: &[Lobe], blend: f32, dir: Vec3) -> f32 {
        let mut r = f32::NEG_INFINITY;
        for lobe in lobes {
            let mut t = lobe.hit(dir);
            if let Some(height) = lobe.shelf {
                let cos = dir.dot(lobe.center.normalize());
                if cos > 1e-3 {
                    t = smin(t, height / cos, SHELF_BLEND);
                }
            }
            r = if r.is_finite() {
                smax(r, t, blend.max(1e-3))
            } else {
                t
            };
        }
        r
    }

    /// Distance along the unit ray `dir` from the origin to the sphere
    fn hit(&self, dir: Vec3) -> f32 {
        let b = dir.dot(self.center);
        b + (self.radius * self.radius - self.center.length_squared() + b * b).sqrt()
    }
}

impl Crater {
    /// Angle from the crater center in units of its radius. Below 1 is
    /// inside
    fn x(&self, dir: Vec3) -> f32 {
        self.spot.x(dir)
    }

    /// Where `dir` sits along the lean, from -1 on the far side to 1 on
    /// the near side, measured in crater radii
    fn side(&self, dir: Vec3) -> f32 {
        let Spot { dir: center, angle } = self.spot;
        ((dir - center * dir.dot(center)).dot(self.tilt) / angle.sin()).clamp(-1.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icosphere_counts() {
        let (v, i) = AsteroidShape::icosphere(0);
        assert_eq!((v.len(), i.len() / 3), (12, 20));
        let (v, i) = AsteroidShape::icosphere(2);
        assert_eq!((v.len(), i.len() / 3), (162, 320));
    }

    #[test]
    fn icosphere_faces_point_outward() {
        let (v, i) = AsteroidShape::icosphere(1);
        for tri in i.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| v[k as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
        }
    }

    #[test]
    fn radius_is_deterministic_per_seed() {
        let dir = Vec3::new(0.3, 0.8, -0.5);
        assert_eq!(shape(1).radius(dir), shape(1).radius(dir));
        assert_ne!(shape(1).radius(dir), shape(2).radius(dir));
    }

    fn shape(seed: u64) -> AsteroidShape {
        AsteroidShape::new(seed, &AsteroidParams::default(), Theme::random(seed))
    }

    #[test]
    fn lobes_contain_the_origin() {
        for seed in 0..50 {
            let shape = shape(seed);
            for lobe in &shape.lobes {
                assert!(lobe.center.length() < lobe.radius);
            }
            assert_eq!(shape.lobes.len(), 3);
            assert_eq!(shape.craters.len(), 2);
        }
    }

    #[test]
    fn mesh_normals_point_outward() {
        let mesh = shape(3).build_mesh();
        let outward = mesh
            .positions
            .iter()
            .zip(&mesh.normals)
            .filter(|(p, n)| p.dot(**n) > 0.0)
            .count();
        assert!(outward as f32 > 0.99 * mesh.vertex_count() as f32);
    }
}
