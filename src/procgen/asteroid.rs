use std::collections::HashMap;
use std::f32::consts::TAU;

use glam::Vec3;

use super::mesh::Mesh;
use super::noise::{Rng, fbm};
use super::sphere::random_dir;
use super::theme::Theme;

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

/// One color scheme per seed, curated from the references. The body
/// covers most of the rock and the second color, a harmonious partner
/// like teal under pink, covers the core, brim, terrace stripes or spots.
/// The shade tints the toon shadow band toward the background hue. The
/// rim is warm and paints crater rims. Space is a saturated background
#[derive(Clone, Copy)]
struct RockColor {
    body: Vec3,
    second: Vec3,
    shade: Vec3,
    rim: Vec3,
    space: Vec3,
}

const fn rgb(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

const TEAL: Vec3 = rgb(0.03, 0.22, 0.22);
const BLUE: Vec3 = rgb(0.05, 0.08, 0.30);
const INDIGO: Vec3 = rgb(0.10, 0.05, 0.30);
const MAGENTA: Vec3 = rgb(0.18, 0.01, 0.12);

#[rustfmt::skip]
const ROCK_COLORS: [RockColor; 10] = [
    // 0 pink and teal, references 39 and 42
    RockColor { body: rgb(0.88, 0.40, 0.62), second: rgb(0.20, 0.62, 0.58), shade: rgb(0.40, 0.30, 0.55), rim: rgb(1.00, 0.78, 0.55), space: TEAL },
    // 1 gold and cobalt, reference 40
    RockColor { body: rgb(0.96, 0.72, 0.25), second: rgb(0.22, 0.40, 0.85), shade: rgb(0.25, 0.40, 0.75), rim: rgb(1.00, 0.92, 0.60), space: BLUE },
    // 2 lavender and mint, references 1 and 2
    RockColor { body: rgb(0.66, 0.56, 0.92), second: rgb(0.50, 0.88, 0.72), shade: rgb(0.45, 0.35, 0.70), rim: rgb(1.00, 0.75, 0.85), space: INDIGO },
    // 3 violet and orange, reference 7
    RockColor { body: rgb(0.52, 0.30, 0.75), second: rgb(1.00, 0.55, 0.25), shade: rgb(0.50, 0.35, 0.75), rim: rgb(1.00, 0.80, 0.40), space: INDIGO },
    // 4 orange and teal, reference 5
    RockColor { body: rgb(0.95, 0.55, 0.28), second: rgb(0.18, 0.45, 0.50), shade: rgb(0.35, 0.40, 0.65), rim: rgb(1.00, 0.85, 0.45), space: INDIGO },
    // 5 crimson and slate, references 20 and 33
    RockColor { body: rgb(0.78, 0.22, 0.28), second: rgb(0.55, 0.62, 0.72), shade: rgb(0.55, 0.15, 0.50), rim: rgb(1.00, 0.55, 0.30), space: MAGENTA },
    // 6 pale blue and crimson, references 22 and 38
    RockColor { body: rgb(0.62, 0.70, 0.78), second: rgb(0.85, 0.30, 0.35), shade: rgb(0.40, 0.20, 0.40), rim: rgb(1.00, 0.85, 0.65), space: MAGENTA },
    // 7 terracotta and olive, reference 19
    RockColor { body: rgb(0.80, 0.45, 0.38), second: rgb(0.45, 0.40, 0.18), shade: rgb(0.35, 0.45, 0.20), rim: rgb(1.00, 0.60, 0.60), space: TEAL },
    // 8 green and forest, reference 21
    RockColor { body: rgb(0.56, 0.82, 0.56), second: rgb(0.12, 0.45, 0.30), shade: rgb(0.15, 0.50, 0.45), rim: rgb(0.90, 0.95, 0.55), space: BLUE },
    // 9 slate and coral, reference 18
    RockColor { body: rgb(0.50, 0.55, 0.64), second: rgb(0.92, 0.50, 0.40), shade: rgb(0.32, 0.55, 0.55), rim: rgb(1.00, 0.60, 0.40), space: TEAL },
];

/// Schemes that suit each theme, as indices into `ROCK_COLORS`. Fiery
/// rocks look best against lava and nature rocks look grown
fn schemes(theme: Theme) -> &'static [usize] {
    match theme {
        Theme::Fiery => &[3, 5, 6, 9],
        Theme::Nature => &[0, 1, 2, 7, 8],
        _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    }
}

/// Largest hue jitter in radians, about 8 degrees
const HUE_JITTER: f32 = 0.14;

/// Rotates `c` by `angle` around the gray axis, which shifts its hue and
/// keeps its brightness. Rodrigues' rotation formula
fn rotate_hue(c: Vec3, angle: f32) -> Vec3 {
    let k = Vec3::ONE.normalize();
    let (sin, cos) = angle.sin_cos();
    (c * cos + k.cross(c) * sin + k * k.dot(c) * (1.0 - cos)).clamp(Vec3::ZERO, Vec3::ONE)
}

/// Emissive on crater rims. Low so it lifts the shadow side without bloom
const RIM_GLOW: f32 = 0.3;

/// Lava core colors. Yellow blobs glow brighter than the orange base
const LAVA: Vec3 = rgb(1.0, 0.45, 0.10);
const LAVA_HOT: Vec3 = rgb(1.0, 0.85, 0.30);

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
    dir: Vec3,
    /// Angular radius in radians
    angle: f32,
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
    dir: Vec3,
    angle: f32,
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

/// A round area on the surface. Used for painted spots, resource patches
/// and knobs
struct Spot {
    dir: Vec3,
    angle: f32,
}

impl Spot {
    /// Angle from the center in units of the spot radius. Below 1 is inside
    fn x(&self, dir: Vec3) -> f32 {
        units_from(dir, self.dir, self.angle)
    }
}

/// Angle from `center` to `dir` in units of `radius`, for round areas on
/// the surface. Both directions must be unit length
fn units_from(dir: Vec3, center: Vec3, radius: f32) -> f32 {
    dir.dot(center).clamp(-1.0, 1.0).acos() / radius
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

        // The first lobe sits near the origin and the second points roughly
        // opposite it for a long axis. Later lobes are smaller and point
        // away from the others, so the silhouette reads as a bean or peanut
        let mut rng = stream(1);
        let mut lobes: Vec<Lobe> = Vec::new();
        let first_dir = random_dir(&mut rng);
        lobes.push(Lobe {
            center: first_dir * rng.range(0.15, 0.3),
            radius: rng.range(0.85, 1.0),
            shelf: None,
        });
        for i in 1..params.lobes.max(1) {
            let mut dir = random_dir(&mut rng);
            for _ in 0..20 {
                if lobes.iter().all(|l| l.center.normalize().dot(dir) < 0.3) {
                    break;
                }
                dir = random_dir(&mut rng);
            }
            let (dist, radius) = if i == 1 {
                dir = (dir * 0.4 - first_dir).normalize();
                (rng.range(0.5, 0.7), rng.range(0.6, 0.8))
            } else {
                (rng.range(0.45, 0.6), rng.range(0.5, 0.7))
            };
            lobes.push(Lobe {
                center: dir * dist,
                radius: radius.max(dist + 0.12),
                shelf: None,
            });
        }

        // The shelf cuts the tip of the second lobe flat
        let mut rng = stream(2);
        if params.shelf {
            let i = 1.min(lobes.len() - 1);
            let lobe = &mut lobes[i];
            let dist = lobe.center.length();
            lobe.shelf = Some(dist + lobe.radius * rng.range(0.55, 0.75));
        }

        // Stretch along the line between the first two lobes until the
        // long axis is `elongation` times the average width
        let long_axis = match lobes.get(1) {
            Some(l) => (l.center - lobes[0].center).normalize(),
            None => first_dir,
        };
        let r = |d: Vec3| lobes_radius(&lobes, params.lobe_blend, d);
        let length = r(long_axis) + r(-long_axis);
        let (t1, t2) = long_axis.any_orthonormal_pair();
        let width = (0..8)
            .map(|k| {
                let a = k as f32 * TAU / 16.0;
                let d = t1 * a.cos() + t2 * a.sin();
                r(d) + r(-d)
            })
            .sum::<f32>()
            / 8.0;
        let stretch = (params.elongation * width / length).clamp(1.0, 1.6);
        let a = stream(8).range(0.0, TAU);
        let brim_axis = t1 * a.cos() + t2 * a.sin();

        let mut shape = AsteroidShape {
            params: *params,
            noise_seed: 0,
            lobes,
            long_axis,
            stretch,
            brim_axis,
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

        // The terrace steps the last lobe down toward its tip
        let mut rng = stream(3);
        shape.terrace = (params.terrace_steps > 0).then(|| Terrace {
            axis: shape.lobe_dir(shape.lobes.len() - 1),
            start: rng.range(0.2, 0.5),
            spacing: rng.range(0.15, 0.25),
            depth: params.terrace_depth,
            count: params.terrace_steps,
        });

        // Craters sit on the side or end of a lobe, sometimes in pairs
        let mut rng = stream(4);
        let crater_count = params.craters as usize;
        while shape.craters.len() < crater_count {
            let (dir, out) = shape.random_lobe_point(&mut rng);
            let angle = params.crater_size * rng.range(0.85, 1.15);
            let depth = params.crater_depth * rng.range(0.85, 1.15);
            // The tube leans the way the lobe surface faces
            let tilt = (out - dir * out.dot(dir)).normalize_or_zero();
            let lean = rng.range(0.3, 0.8);
            shape.craters.push(Crater {
                dir,
                angle,
                depth,
                tilt,
                lean,
            });

            if shape.craters.len() < crater_count && rng.next_f32() < 0.5 {
                let (t1, t2) = dir.any_orthonormal_pair();
                let a = rng.range(0.0, TAU);
                let side = t1 * a.cos() + t2 * a.sin();
                let small = angle * rng.range(0.6, 0.85);
                let gap = (angle + small) * 1.3;
                shape.craters.push(Crater {
                    dir: (dir * gap.cos() + side * gap.sin()).normalize(),
                    angle: small,
                    depth: depth * 0.8,
                    tilt,
                    lean,
                });
            }
        }

        let mut rng = stream(5);
        shape.spots = (0..params.spots)
            .map(|_| Spot {
                dir: random_dir(&mut rng),
                // Mostly small spots with a few bigger blotches
                angle: if rng.next_f32() < 0.75 {
                    rng.range(0.02, 0.05)
                } else {
                    rng.range(0.06, 0.1)
                },
            })
            .collect();

        let mut rng = stream(6);
        let pool = schemes(theme);
        let mut color = ROCK_COLORS[rng.pick(pool)];
        shape.noise_seed = rng.next_u64() as u32;
        // One hue rotation for every color keeps the harmony while no two
        // seeds match exactly
        let angle = rng.range(-HUE_JITTER, HUE_JITTER);
        let value = rng.range(0.95, 1.05);
        color.body = rotate_hue(color.body * value, angle);
        color.second = rotate_hue(color.second * value, angle);
        color.rim = rotate_hue(color.rim, angle);
        color.shade = rotate_hue(color.shade, angle);
        shape.color = color;
        let mut rng = stream(10);
        shape.lobe_tones = (0..shape.lobes.len())
            .map(|_| rng.range(0.88, 1.1))
            .collect();

        // The slab sits on the side of a lobe, from its own stream
        let mut rng = stream(9);
        if params.slab {
            let (dir, _) = shape.random_lobe_point(&mut rng);
            shape.slab = Some(Slab {
                dir,
                angle: rng.range(0.3, 0.45),
                height: shape.body_radius(dir) + rng.range(0.08, 0.14),
            });
        }

        // Knobs stay out of craters and do not overlap each other
        let mut rng = stream(7);
        for _ in 0..params.knobs * 10 {
            if shape.knobs.len() >= params.knobs as usize {
                break;
            }
            let knob = Spot {
                dir: random_dir(&mut rng),
                angle: rng.range(0.08, 0.14),
            };
            let free = shape.knobs.iter().all(|k| {
                k.dir.dot(knob.dir).clamp(-1.0, 1.0).acos() > (k.angle + knob.angle) * 1.5
            });
            if free && !shape.in_crater(knob.dir) {
                shape.knobs.push(knob);
            }
        }

        shape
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
        lobes_radius(&self.lobes, self.params.lobe_blend, q / len) / len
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
            let cos = dir.dot(slab.dir);
            let x = cos.clamp(-1.0, 1.0).acos() / slab.angle;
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
            terrace += (self.terrace_drop(crater.dir) - terrace) * level;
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

    /// Positive on every other terrace step and negative elsewhere. Its
    /// size is the cosine distance to the nearest riser
    fn terrace_field(&self, dir: Vec3) -> f32 {
        let Some(terrace) = &self.terrace else {
            return -1.0;
        };
        let c = dir.dot(terrace.axis);
        let mut passed = 0;
        let mut nearest = f32::INFINITY;
        for k in 0..terrace.count {
            let edge = terrace.start + k as f32 * terrace.spacing + 0.5 * TERRACE_RISER;
            passed += (c > edge) as u32;
            nearest = nearest.min((c - edge).abs());
        }
        if passed % 2 == 1 { nearest } else { -nearest }
    }

    /// Brightness of the lobe that forms the surface along `dir`. Where
    /// two lobes meet the tones blend over a narrow band on the crease
    fn lobe_tone(&self, dir: Vec3) -> f32 {
        let q = self.unstretch(dir).normalize();
        let (mut best, mut next) = ((f32::NEG_INFINITY, 1.0), (f32::NEG_INFINITY, 1.0));
        for (lobe, &tone) in self.lobes.iter().zip(&self.lobe_tones) {
            let t = lobe.hit(q);
            if t > best.0 {
                next = best;
                best = (t, tone);
            } else if t > next.0 {
                next = (t, tone);
            }
        }
        if !next.0.is_finite() {
            return best.1;
        }
        let w = 0.5 + 0.5 * smoothstep(0.0, 0.03, best.0 - next.0);
        next.1 + (best.1 - next.1) * w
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

    /// Whether `dir` falls in a crust hole that shows a lava core
    fn on_lava(&self, dir: Vec3) -> bool {
        self.params.lava
            && self.params.crust > 0.0
            && self.crust_noise(dir) < 0.0
            && self.brim_amount(dir) <= 0.5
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
            .map(|c| (c.dir, c.angle * CRATER_FLOOR))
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

    /// Dark background color in a hue that contrasts with the rock
    pub fn space_color(&self) -> Vec3 {
        self.color.space
    }

    /// The saturated rock color for this seed
    pub fn rock_color(&self) -> Vec3 {
        self.color.body
    }

    /// The warm rim color for this seed
    pub fn rim_color(&self) -> Vec3 {
        self.color.rim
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

    /// Rock paint along `dir`. Crater floors take the shadow hue, crater
    /// rims the rim color, and the core, brim, terrace stripes and some
    /// spots the second color.
    ///
    /// Each hard edged region is a layer with a signed field that is
    /// positive inside. Layers stack bottom to top. The vertex keeps the
    /// topmost layer it is near as its paint, and everything under that as
    /// its color, so the shader can cut a crisp edge between the two
    fn paint(&self, dir: Vec3) -> Paint {
        let c = self.color;
        let crust = self.params.crust > 0.0;
        let lava = crust && self.params.lava;
        let floor = c.body * c.shade * 0.5;
        // Rocks with no crust or terrace get the second color on their
        // spots so every rock shows two tones
        let spot_color = if !crust && self.terrace.is_none() {
            Ink::Color(c.second)
        } else {
            Ink::Darken(0.8)
        };

        // The core shows through crust holes, except where the brim covers it
        let core = |d: Vec3| (-self.crust_noise(d)).min(self.brim_x(d) - 1.5);
        let mut layers: Vec<Layer> = Vec::new();
        if self.terrace.is_some() {
            layers.push(Layer::new(|d| self.terrace_field(d), Ink::Color(c.second)));
        }
        let core_layer = layers.len();
        if crust {
            let core_color = if lava { LAVA } else { c.second };
            layers.push(Layer::new(core, Ink::Color(core_color)));
            if self.params.brim > 0.0 {
                layers.push(Layer::new(|d| 1.5 - self.brim_x(d), Ink::Color(c.second)));
            }
        }
        let hot_layer = layers.len();
        if lava {
            // Mottled yellow blobs on the orange base
            let hot = move |d: Vec3| {
                (fbm(d * 6.0, 2, self.noise_seed.wrapping_add(31)) - 0.12).min(core(d))
            };
            layers.push(Layer::new(hot, Ink::Color(LAVA_HOT)));
        }
        // Noise on the spot distance makes a wobbly painted outline
        let spots = |d: Vec3| {
            self.spots
                .iter()
                .enumerate()
                .fold(f32::NEG_INFINITY, |f, (i, spot)| {
                    let wobble =
                        0.6 * fbm(d * 14.0, 2, self.noise_seed.wrapping_add(50 + i as u32));
                    f.max((0.975 - spot.x(d) - wobble) * spot.angle)
                })
        };
        layers.push(Layer::new(spots, spot_color));
        // Resource paint stays on rock where a patch overlaps lava
        let patches = move |d: Vec3| {
            let f = self.patches.iter().fold(f32::NEG_INFINITY, |f, spot| {
                f.max((0.95 - spot.x(d)) * spot.angle)
            });
            if lava { f.min(-core(d)) } else { f }
        };
        layers.push(Layer::new(patches, Ink::Color(c.body * 0.7)));
        // The rim color covers the whole raised bump so it reads as a thick ring
        let rims = |d: Vec3| {
            self.craters.iter().fold(f32::NEG_INFINITY, |f, crater| {
                let x = crater.x(d);
                f.max((x - 0.98).min(1.3 - x) * crater.angle)
            })
        };
        let rim_layer = layers.len();
        layers.push(Layer::new(rims, Ink::Color(c.rim)));
        // Crater floors are a very dark shadow tone so the tubes read as deep holes
        let floors = |d: Vec3| {
            self.craters.iter().fold(f32::NEG_INFINITY, |f, crater| {
                f.max((0.95 - crater.x(d)) * crater.angle)
            })
        };
        let floor_layer = layers.len();
        layers.push(Layer::new(floors, Ink::Color(floor)));

        let masks: Vec<f32> = layers
            .iter()
            .map(|layer| edge_mask(&*layer.field, dir))
            .collect();
        let top = masks.iter().rposition(|&m| m > 0.0);

        // Everything below the top layer, each cut hard at its edge
        let mut under = c.body * self.lobe_tone(dir);
        for (layer, &m) in layers.iter().zip(&masks).take(top.unwrap_or(layers.len())) {
            if m > 0.5 {
                under = layer.ink.over(under);
            }
        }
        let (paint, mask) = match top {
            Some(i) => (layers[i].ink.over(under), masks[i]),
            None => (under, 0.0),
        };

        // A soft dark ring hugs each building base
        let mut contact: f32 = 0.0;
        for pad in &self.pads {
            let x = pad.spot.x(dir);
            contact = contact.max(smoothstep(0.8, 1.0, x) * (1.0 - smoothstep(1.0, 1.35, x)));
        }
        let shade = 1.0 - 0.3 * 0.8 * contact;

        // Glow stays soft since bloom blurs it anyway
        let (rim, dark) = (masks[rim_layer], masks[floor_layer]);
        let mut emissive = RIM_GLOW * rim;
        if lava {
            emissive += masks[core_layer] * (0.8 + 0.8 * masks[hot_layer]);
        }
        Paint {
            under: under * shade,
            paint: paint * shade,
            mask,
            emissive: emissive * (1.0 - dark),
        }
    }

    /// Displaced icosphere with smooth normals and vertex colors
    pub fn build_mesh(&self) -> Mesh {
        let (dirs, indices) = icosphere(SUBDIVISIONS);
        let positions: Vec<Vec3> = dirs.iter().map(|&d| self.surface(d)).collect();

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

        let mut mesh = Mesh::default();
        for i in 0..positions.len() {
            let p = self.paint(dirs[i]);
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
}

/// Smooth max of the lobe hits along the unit ray `dir`, before the stretch
fn lobes_radius(lobes: &[Lobe], blend: f32, dir: Vec3) -> f32 {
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

impl Lobe {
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
        units_from(dir, self.dir, self.angle)
    }

    /// Where `dir` sits along the lean, from -1 on the far side to 1 on
    /// the near side, measured in crater radii
    fn side(&self, dir: Vec3) -> f32 {
        ((dir - self.dir * dir.dot(self.dir)).dot(self.tilt) / self.angle.sin()).clamp(-1.0, 1.0)
    }
}

/// Polynomial smooth max with blend width `k`
fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// Polynomial smooth min with blend width `k`
fn smin(a: f32, b: f32, k: f32) -> f32 {
    -smax(-a, -b, k)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rock paint for one vertex. The shader shows `paint` where the
/// interpolated `mask` passes 0.5 and `under` elsewhere
struct Paint {
    under: Vec3,
    paint: Vec3,
    mask: f32,
    emissive: f32,
}

/// How a paint layer changes the color under it
#[derive(Clone, Copy)]
enum Ink {
    Color(Vec3),
    Darken(f32),
}

impl Ink {
    fn over(self, under: Vec3) -> Vec3 {
        match self {
            Ink::Color(c) => c,
            Ink::Darken(k) => under * k,
        }
    }
}

/// One hard edged paint region. `field` is positive inside
struct Layer<'a> {
    field: Box<dyn Fn(Vec3) -> f32 + 'a>,
    ink: Ink,
}

impl<'a> Layer<'a> {
    fn new(field: impl Fn(Vec3) -> f32 + 'a, ink: Ink) -> Self {
        Layer {
            field: Box::new(field),
            ink,
        }
    }
}

/// Width in radians over which a paint mask ramps from 0 to 1. About 2.5
/// icosphere edges, so the triangles on an edge see a linear mask and
/// agree on which layer is on top
const PAINT_RAMP: f32 = 0.045;

/// Paint mask for a field along unit `dir`, 0.5 on the field's zero line.
/// Dividing by the gradient turns any field into an angle from its edge, so
/// one ramp width works for cosines, noise and crater radii alike
fn edge_mask(field: &dyn Fn(Vec3) -> f32, dir: Vec3) -> f32 {
    const EPS: f32 = 1e-3;
    let f = field(dir);
    if !f.is_finite() {
        return if f > 0.0 { 1.0 } else { 0.0 };
    }
    let (t1, t2) = dir.any_orthonormal_pair();
    let gx = (field((dir + t1 * EPS).normalize()) - f) / EPS;
    let gy = (field((dir + t2 * EPS).normalize()) - f) / EPS;
    let angle = f / (gx * gx + gy * gy).sqrt().max(1e-4);
    (0.5 + angle / PAINT_RAMP).clamp(0.0, 1.0)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icosphere_counts() {
        let (v, i) = icosphere(0);
        assert_eq!((v.len(), i.len() / 3), (12, 20));
        let (v, i) = icosphere(2);
        assert_eq!((v.len(), i.len() / 3), (162, 320));
    }

    #[test]
    fn icosphere_faces_point_outward() {
        let (v, i) = icosphere(1);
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
