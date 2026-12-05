//! Prop archetypes. Each one is built once per seed and drawn instanced.
//! Every mesh has its base at the origin, points up along +y, and covers a
//! footprint of radius about 1. A dark skirt sinks below y = 0 so the
//! building never floats on curved ground

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::mesh::Mesh;
use super::noise::Rng;
use super::palette::Palette;
use super::shapes::{
    GLOW, Profile, ROUND, ball, capsule_disc, dashes, dome, funnel, gem, hex_prism, prism,
    rounded_cylinder, sweep, torus, windows,
};
use super::sphere::GOLDEN_ANGLE;

/// How far the skirt reaches below the ground
const SKIRT: f32 = -0.6;

/// Warm yellow for building windows, like the lit windows in the
/// references
const WINDOW: Vec3 = Vec3::new(1.0, 0.82, 0.35);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Dock,
    Thruster,
    Hub,
    Silo,
    Tank,
    Extractor,
    Solar,
    Jar,
    Hatch,
    Pebble,
    Tile,
    Shard,
    Cube,
    Bush,
    Berry,
    Shroom,
    Tuft,
    Sprig,
    Tentacle,
    Eye,
}

impl Kind {
    /// Docks and thrusters, the big props that break the silhouette
    pub fn is_hero(self) -> bool {
        matches!(self, Kind::Dock | Kind::Thruster)
    }

    pub const ALL: [Kind; 20] = [
        Kind::Dock,
        Kind::Thruster,
        Kind::Hub,
        Kind::Silo,
        Kind::Tank,
        Kind::Extractor,
        Kind::Solar,
        Kind::Jar,
        Kind::Hatch,
        Kind::Pebble,
        Kind::Tile,
        Kind::Shard,
        Kind::Cube,
        Kind::Bush,
        Kind::Berry,
        Kind::Shroom,
        Kind::Tuft,
        Kind::Sprig,
        Kind::Tentacle,
        Kind::Eye,
    ];

    /// The small pieces that fill resource patches
    pub const PIECES: [Kind; 4] = [Kind::Pebble, Kind::Tile, Kind::Shard, Kind::Cube];

    /// Footprint radius in mesh units
    pub fn footprint(self) -> f32 {
        match self {
            Kind::Solar => 0.92,
            Kind::Extractor => 0.7,
            Kind::Thruster => 0.8,
            Kind::Jar => 0.65,
            Kind::Bush | Kind::Berry | Kind::Shroom => 0.9,
            Kind::Tuft | Kind::Sprig => 0.5,
            Kind::Tentacle => 0.5,
            k if k.is_piece() => 0.5,
            _ => 1.0,
        }
    }

    /// Whether pipes connect to this kind
    pub fn piped(self) -> bool {
        matches!(
            self,
            Kind::Dock
                | Kind::Thruster
                | Kind::Hub
                | Kind::Silo
                | Kind::Tank
                | Kind::Extractor
                | Kind::Jar
                | Kind::Hatch
        )
    }

    /// Whether this is a small resource piece that sits in a patch
    pub fn is_piece(self) -> bool {
        Kind::PIECES.contains(&self)
    }

    /// Color of a resource piece. Blue pebbles, gold hex tiles, green shards
    /// and violet cubes, like references 5, 8, 10, 11, 18 and 19
    pub fn piece_color(self) -> Vec3 {
        match self {
            Kind::Pebble => Vec3::new(0.15, 0.35, 0.95),
            Kind::Tile => Vec3::new(1.00, 0.78, 0.18),
            Kind::Shard => Vec3::new(0.35, 0.90, 0.45),
            _ => Vec3::new(0.55, 0.30, 1.00),
        }
    }

    /// Per instance color change. Buildings vary a little in brightness so
    /// copies do not look stamped, and plants shift hue more
    pub fn random_tint(self, rng: &mut Rng) -> Vec3 {
        match self {
            Kind::Bush | Kind::Berry | Kind::Shroom | Kind::Tuft | Kind::Sprig | Kind::Tentacle => {
                Vec3::new(
                    rng.range(0.85, 1.1),
                    rng.range(0.9, 1.1),
                    rng.range(0.85, 1.1),
                )
            }
            _ => Vec3::splat(rng.range(0.92, 1.05)),
        }
    }

    /// A piece type that contrasts with the rock, rolled per patch
    pub fn random_piece(rng: &mut Rng, rock: Vec3) -> Kind {
        // Any of the three farthest, so patches on one rock can differ
        rng.pick_far(&Kind::PIECES, 3, |k| k.piece_color().distance(rock))
    }
}

/// Extractors hold a blue glass lens in an orange ring, like references 2
/// and 40
const LENS: Vec3 = Vec3::new(0.35, 0.75, 1.0);
const LENS_RING: Vec3 = Vec3::new(1.0, 0.55, 0.2);

/// Builders for every prop archetype in this palette's colors
impl Palette {
    /// The base every building stands on, reaching below the ground so it
    /// never floats over a dip
    fn skirt(&self, r: f32, top: f32, bevel: f32) -> Mesh {
        rounded_cylinder(r, SKIRT, top, bevel, self.skirt, 0.0)
    }

    pub fn build(&self, kind: Kind, rng: &mut Rng) -> Mesh {
        match kind {
            Kind::Dock => self.dock(rng),
            Kind::Thruster => self.thruster(rng),
            Kind::Hub => self.hub(rng),
            Kind::Silo => self.silo(rng),
            Kind::Tank => self.tank(rng),
            Kind::Extractor => self.extractor(rng),
            Kind::Solar => self.solar(),
            Kind::Jar => self.jar(rng),
            Kind::Hatch => self.hatch(rng),
            Kind::Pebble => dome(0.6, 0.4, 0.0, kind.piece_color(), 0.2),
            Kind::Tile => hex_prism(0.75, -0.2, 0.12, kind.piece_color(), 0.3),
            Kind::Shard => Self::ore(kind.piece_color(), 0.4, rng),
            Kind::Cube => prism(4, 0.6, -0.2, 0.65, kind.piece_color(), 0.8),
            Kind::Bush => self.bush(rng),
            Kind::Berry => self.berry(rng),
            Kind::Shroom => self.shroom(rng),
            Kind::Tuft => self.tuft(rng),
            Kind::Sprig => self.sprig(),
            Kind::Tentacle => self.tentacle(rng),
            Kind::Eye => self.eye(),
        }
    }

    /// A big flat landing disc with rings, rim lights and a rocket
    fn dock(&self, rng: &mut Rng) -> Mesh {
        let h = rng.range(0.2, 0.26);
        Mesh::merge([
            self.skirt(1.0, 0.1, 0.05),
            capsule_disc(1.0, 0.04, h, 0.08, self.body, 0.0),
            torus(1.0, 0.035, 0.12, self.glow, GLOW),
            torus(0.88, 0.045, h, self.accent, 0.0),
            dashes(0.74, h, 20, 0.045, self.lights, GLOW),
            capsule_disc(0.58, h - 0.05, h + 0.06, 0.04, self.accent, 0.0),
            torus(0.5, 0.03, h + 0.06, self.glow, GLOW),
            capsule_disc(0.42, h + 0.04, h + 0.1, 0.03, self.body, 0.0),
            self.rocket()
                .transformed(Mat4::from_translation(Vec3::Y * (h + 0.1))),
        ])
    }

    /// A small rocket with fins standing on the dock
    fn rocket(&self) -> Mesh {
        let mut mesh = Mesh::merge([
            funnel(0.07, 0.12, 0.0, 0.12, self.skirt, self.glow),
            capsule_disc(0.14, 0.1, 0.62, 0.06, self.body, 0.0),
            torus(0.14, 0.03, 0.3, self.accent, 0.0),
            windows(0.14, 0.39, 3, 0.025, 0.03, WINDOW, GLOW),
            torus(0.13, 0.015, 0.47, self.lights, GLOW),
            dome(0.13, 0.28, 0.6, self.accent, 0.0),
        ]);
        let fin = capsule_disc(1.0, -0.5, 0.5, 0.3, self.accent, 0.0);
        for i in 0..3 {
            let a = i as f32 * TAU / 3.0;
            let m = Mat4::from_rotation_y(a)
                * Mat4::from_translation(Vec3::new(0.14, 0.18, 0.0))
                * Mat4::from_scale(Vec3::new(0.1, 0.16, 0.02));
            mesh.append(&fin, m);
        }
        mesh
    }

    /// A funnel that points out of the asteroid, on a collar
    fn thruster(&self, rng: &mut Rng) -> Mesh {
        let top = rng.range(1.4, 1.8);
        Mesh::merge([
            self.skirt(0.65, 0.2, 0.05),
            capsule_disc(0.7, 0.1, 0.5, 0.14, self.body, 0.0),
            torus(0.71, 0.06, 0.3, self.accent, 0.0),
            rounded_cylinder(0.36, 0.45, 0.85, 0.05, self.body, 0.0),
            torus(0.37, 0.04, 0.7, self.glow, GLOW),
            funnel(0.32, 0.8, 0.82, top, self.body, self.glow),
            torus(0.79, 0.05, top, self.accent, 0.0),
        ])
    }

    /// A round platform with a glowing rim and a domed tower
    fn hub(&self, rng: &mut Rng) -> Mesh {
        let tower = rng.range(1.2, 1.8);
        let r = rng.range(0.34, 0.42);
        // Rows of windows up the tower, more on taller ones
        let rows = ((tower - 0.9) / 0.28) as u32;
        let mut parts: Vec<Mesh> = (0..rows)
            .map(|i| windows(r, 0.8 + 0.28 * i as f32, 6, 0.05, 0.07, WINDOW, GLOW))
            .collect();
        parts.extend([
            self.skirt(1.0, 0.12, 0.05),
            capsule_disc(1.0, 0.08, 0.32, 0.1, self.body, 0.0),
            torus(0.99, 0.04, 0.2, self.glow, GLOW),
            torus(0.72, 0.05, 0.32, self.accent, 0.0),
            dashes(0.86, 0.32, 14, 0.055, self.lights, GLOW),
            rounded_cylinder(r, 0.3, tower, 0.08, self.body, 0.0),
            capsule_disc(r + 0.04, 0.5, 0.62, 0.05, self.accent, 0.0),
            torus(r, 0.03, tower - 0.12, self.glow, GLOW),
            dome(r * 0.92, r * 0.8, tower - 0.02, self.glow * 0.8, 0.3),
        ]);
        Mesh::merge(parts)
    }

    /// Two or three stacked cylinders with bands and an antenna
    fn silo(&self, rng: &mut Rng) -> Mesh {
        let mut parts = vec![self.skirt(0.7, 0.1, 0.05)];
        let mut y = 0.04;
        let mut r = 0.7;
        let stacks = 2 + rng.below(2);
        for i in 0..stacks {
            let h = rng.range(0.6, 0.9);
            parts.push(capsule_disc(r, y, y + h, 0.12 * r, self.body, 0.0));
            if i == 0 {
                parts.push(windows(r, y + h * 0.25, 8, 0.06, 0.06, WINDOW, GLOW));
            }
            let band = if i % 2 == 0 {
                (self.accent, 0.0)
            } else {
                (self.glow, GLOW)
            };
            parts.push(torus(r, 0.05 * r.max(0.5), y + h * 0.5, band.0, band.1));
            y += h - 0.04;
            r *= 0.78;
        }
        parts.push(dome(r, r * 0.7, y, self.accent, 0.0));
        let tip = y + r * 0.7;
        parts.push(rounded_cylinder(
            0.035,
            tip - 0.05,
            tip + 0.3,
            0.015,
            self.skirt,
            0.0,
        ));
        parts.push(capsule_disc(
            0.06,
            tip + 0.28,
            tip + 0.4,
            0.06,
            self.lights,
            GLOW,
        ));
        Mesh::merge(parts)
    }

    /// A pill shaped storage tank on a pad
    fn tank(&self, rng: &mut Rng) -> Mesh {
        let r = rng.range(0.55, 0.7);
        let h = rng.range(1.3, 1.9);
        Mesh::merge([
            self.skirt(0.9, 0.08, 0.05),
            capsule_disc(0.9, 0.02, 0.16, 0.06, self.body, 0.0),
            capsule_disc(r, 0.12, 0.12 + h, r * 0.9, self.accent, 0.0),
            torus(r, 0.05, 0.12 + h * 0.5, self.body, 0.0),
            torus(r * 0.75, 0.03, 0.12 + h * 0.85, self.lights, GLOW),
        ])
    }

    /// A short body holding up a ring with a glowing lens, facing sideways
    fn extractor(&self, rng: &mut Rng) -> Mesh {
        let ring = rng.range(0.36, 0.44);
        let center = 0.9 + ring;
        // The ring and lens stand up on their side
        let stand = Mat4::from_translation(Vec3::Y * center)
            * Mat4::from_quat(Quat::from_rotation_x(FRAC_PI_2));
        Mesh::merge([
            self.skirt(0.6, 0.1, 0.05),
            rounded_cylinder(0.55, 0.04, 0.5, 0.12, self.body, 0.0),
            torus(0.56, 0.045, 0.3, self.accent, 0.0),
            windows(0.55, 0.16, 8, 0.05, 0.045, WINDOW, GLOW),
            rounded_cylinder(0.14, 0.45, center - ring + 0.05, 0.03, self.skirt, 0.0),
            torus(ring, 0.1, 0.0, LENS_RING, 0.0).transformed(stand),
            capsule_disc(ring * 0.85, -0.04, 0.04, 0.03, LENS, 1.5).transformed(stand),
        ])
    }

    /// A hexagon panel on a short stem, with spokes across it
    fn solar(&self) -> Mesh {
        let panel = Vec3::new(0.6, 0.88, 1.0);
        let mut mesh = Mesh::merge([
            self.skirt(0.1, 0.55, 0.03),
            hex_prism(1.0, 0.5, 0.58, self.body, 0.0),
            hex_prism(0.9, 0.58, 0.62, panel, 0.6),
            capsule_disc(0.12, 0.58, 0.66, 0.03, self.body, 0.0),
        ]);
        let spoke = capsule_disc(1.0, -0.5, 0.5, 0.2, self.body, 0.0);
        for i in 0..3 {
            let m = Mat4::from_rotation_y(i as f32 * FRAC_PI_3)
                * Mat4::from_translation(Vec3::Y * 0.625)
                * Mat4::from_scale(Vec3::new(0.85, 0.03, 0.035));
            mesh.append(&spoke, m);
        }
        mesh
    }

    /// A glass jar holding a glowing blob, like a lava lamp. The glass is left
    /// out so the blob shows between the posts that hold the lid
    fn jar(&self, rng: &mut Rng) -> Mesh {
        let top = rng.range(1.1, 1.4);
        let mut mesh = Mesh::merge([
            self.skirt(0.6, 0.1, 0.05),
            capsule_disc(0.6, 0.04, 0.34, 0.08, self.body, 0.0),
            torus(0.6, 0.04, 0.3, self.accent, 0.0),
            windows(0.6, 0.17, 8, 0.05, 0.045, WINDOW, GLOW),
            capsule_disc(0.3, 0.42, top - 0.08, 0.3, self.glow, GLOW * 0.6),
            capsule_disc(0.55, top, top + 0.12, 0.05, self.body, 0.0),
            dome(0.42, 0.25, top + 0.1, self.accent, 0.0),
        ]);
        let post = rounded_cylinder(0.035, 0.3, top + 0.02, 0.01, self.skirt, 0.0);
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.5) / 4.0;
            mesh.append(
                &post,
                Mat4::from_translation(Vec3::new(0.48 * a.cos(), 0.0, 0.48 * a.sin())),
            );
        }
        mesh
    }

    /// A thick disc with knobs around the edge, set nearly flat into the
    /// ground, like references 14 and 20
    fn hatch(&self, rng: &mut Rng) -> Mesh {
        let knobs = rng.int(6, 8);
        let mut mesh = Mesh::merge([
            self.skirt(1.0, 0.04, 0.03),
            capsule_disc(1.0, 0.0, 0.2, 0.08, self.body, 0.0),
            torus(0.78, 0.05, 0.2, self.accent, 0.0),
            capsule_disc(0.62, 0.14, 0.26, 0.05, self.skirt, 0.0),
            dashes(0.4, 0.26, 8, 0.04, self.lights, GLOW),
        ]);
        let knob = ball(0.09, 0.2, self.accent, 0.0);
        for i in 0..knobs {
            let a = TAU * i as f32 / knobs as f32;
            mesh.append(
                &knob,
                Mat4::from_translation(Vec3::new(0.9 * a.cos(), 0.0, 0.9 * a.sin())),
            );
        }
        mesh
    }

    /// A ball of radius 1 stretched to `size` and leaned so its top points
    /// along `up`, centered at `at`
    fn egg(size: Vec3, up: Vec3, at: Vec3, color: Vec3, emissive: f32) -> Mesh {
        let m = Mat4::from_scale_rotation_translation(
            size,
            Quat::from_rotation_arc(Vec3::Y, up.normalize()),
            at,
        );
        ball(1.0, 0.0, color, emissive).transformed(m)
    }

    /// `count` small balls spread over the upper part of a sphere, like
    /// berries or spots. Uses a golden angle spiral so they never bunch up
    fn dots(center: Vec3, r: f32, count: u32, size: f32, color: Vec3, emissive: f32) -> Mesh {
        let dot = ball(size, 0.0, color, emissive);
        let mut mesh = Mesh::default();
        for k in 0..count {
            let y = 0.9 - 1.2 * (k as f32 + 0.5) / count as f32;
            let ring = (1.0 - y * y).sqrt();
            let a = k as f32 * GOLDEN_ANGLE;
            let n = Vec3::new(ring * a.cos(), y, ring * a.sin());
            mesh.append(&dot, Mat4::from_translation(center + n * r));
        }
        mesh
    }

    /// A clump of two to four tall eggs leaning apart, like the bushes in
    /// references 9 and 19. Every other egg is a shade darker
    fn bush(&self, rng: &mut Rng) -> Mesh {
        let f = &self.flora;
        let count = 2 + rng.below(3);
        let mut mesh = Mesh::default();
        for i in 0..count {
            let a = TAU * i as f32 / count as f32 + rng.range(-0.4, 0.4);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let (r, h, d) = if i == 0 {
                (0.45, rng.range(1.3, 1.7), 0.0)
            } else {
                (rng.range(0.28, 0.38), rng.range(0.8, 1.1), 0.5)
            };
            let color = if i % 2 == 0 { f.leaf } else { f.leaf * 0.82 };
            let up = Vec3::Y + out * d * 0.6;
            let at = out * d + Vec3::Y * (h * 0.5 - 0.15);
            mesh.append(
                &Self::egg(Vec3::new(r, h * 0.5, r), up, at, color, 0.0),
                Mat4::IDENTITY,
            );
        }
        mesh
    }

    /// A round bush covered in berries, sometimes with a flower on top, like
    /// reference 9
    fn berry(&self, rng: &mut Rng) -> Mesh {
        let f = &self.flora;
        let top = Vec3::new(0.0, 0.35, 0.0);
        let mut mesh = Mesh::merge([
            ball(0.6, 0.35, f.leaf, 0.0),
            ball(0.38, 0.1, f.leaf * 0.85, 0.0)
                .transformed(Mat4::from_translation(Vec3::new(0.5, 0.0, 0.2))),
            Self::dots(top, 0.6, 14, 0.08, f.fruit, 0.0),
        ]);
        if rng.next_f32() < 0.5 {
            let petal = ball(1.0, 0.0, Vec3::new(0.98, 0.93, 0.78), 0.0);
            let y = 0.98;
            for i in 0..5 {
                let a = TAU * i as f32 / 5.0;
                let m = Mat4::from_translation(Vec3::new(0.2 * a.cos(), y, -0.2 * a.sin()))
                    * Mat4::from_rotation_y(a)
                    * Mat4::from_scale(Vec3::new(0.2, 0.06, 0.12));
                mesh.append(&petal, m);
            }
            mesh.append(&ball(0.09, y + 0.03, f.fruit, 0.0), Mat4::IDENTITY);
        }
        mesh
    }

    /// Two or three flat rounded caps on short stems with spots on top, like
    /// the fungus in reference 18
    fn shroom(&self, rng: &mut Rng) -> Mesh {
        let f = &self.flora;
        let count = 2 + rng.below(2);
        let mut mesh = Mesh::default();
        for i in 0..count {
            let a = TAU * i as f32 / count as f32 + rng.range(-0.5, 0.5);
            let d = if i == 0 { 0.0 } else { 0.45 };
            let r = if i == 0 { 0.5 } else { rng.range(0.3, 0.4) };
            let h = if i == 0 { 0.6 } else { rng.range(0.25, 0.45) };
            let tilt = Quat::from_rotation_arc(
                Vec3::Y,
                Vec3::new(d * a.cos(), 1.0, d * a.sin()).normalize(),
            );
            let base = Vec3::new(d * a.cos(), 0.0, d * a.sin());
            let mut cap = Mesh::merge([
                rounded_cylinder(0.1, SKIRT, h, 0.04, f.grass, 0.0),
                capsule_disc(r, h - 0.06, h + 0.12, 0.08, f.leaf, 0.0),
            ]);
            let spots = rng.int(3, 5);
            for k in 0..spots {
                let sa = k as f32 * GOLDEN_ANGLE + a;
                let sd = r * (0.2 + 0.55 * k as f32 / spots as f32);
                let m = Mat4::from_translation(Vec3::new(sd * sa.cos(), h + 0.12, sd * sa.sin()))
                    * Mat4::from_scale(Vec3::new(1.0, 0.35, 1.0));
                cap.append(&ball(r * 0.18, 0.0, f.fruit, 0.0), m);
            }
            mesh.append(&cap, Mat4::from_rotation_translation(tilt, base));
        }
        mesh
    }

    /// A tuft of thin blades of mixed heights splayed out from one point
    fn tuft(&self, rng: &mut Rng) -> Mesh {
        let mut mesh = Mesh::default();
        let blade = gem(0.09, 1.0, self.flora.grass, 0.0);
        for i in 0..7 {
            let a = i as f32 * TAU / 7.0 + rng.range(-0.3, 0.3);
            let lean = if i == 0 { 0.0 } else { rng.range(0.3, 0.7) };
            let h = rng.range(0.6, 1.2);
            let m = Mat4::from_rotation_y(a)
                * Mat4::from_rotation_z(lean)
                * Mat4::from_scale(Vec3::new(1.0, h, 1.0));
            mesh.append(&blade, m);
        }
        mesh
    }

    /// A few small glowing crystals growing from one spot
    fn sprig(&self) -> Mesh {
        let color = self.glow.lerp(Vec3::ONE, 0.3);
        let crystal = gem(0.14, 1.0, color, 1.2);
        let mut mesh = Mesh::default();
        for (i, h) in [1.0, 0.7, 0.55, 0.65].into_iter().enumerate() {
            let a = i as f32 * TAU / 3.0;
            let lean = if i == 0 { 0.0 } else { 0.5 };
            let m = Mat4::from_rotation_y(a)
                * Mat4::from_rotation_z(lean)
                * Mat4::from_scale(Vec3::splat(h));
            mesh.append(&crystal, m);
        }
        mesh
    }

    /// A flat broken chunk of ore, like the green shards in reference 11 and
    /// the flakes in 18. A bottom ring sinks into the ground, an inset top
    /// ring makes the bevel and a fan closes the top. Every corner is jittered
    /// so the outline is uneven. Each facet is flat and shaded by how far it
    /// faces up, so the top stays bright and the sides fall dark like
    /// polished metal
    fn ore(color: Vec3, emissive: f32, rng: &mut Rng) -> Mesh {
        let n = 5 + rng.below(3);
        let at = |a: f32| Vec3::new(a.cos(), 0.0, -a.sin());
        let mut bottom = Vec::new();
        let mut top = Vec::new();
        for i in 0..n {
            let a = TAU * (i as f32 + rng.range(-0.3, 0.3)) / n as f32;
            let r = rng.range(0.75, 1.0);
            bottom.push(at(a) * r - Vec3::Y * 0.2);
            top.push(
                at(a + rng.range(-0.1, 0.1)) * r * rng.range(0.55, 0.75)
                    + Vec3::Y * rng.range(0.2, 0.3),
            );
        }
        let peak = Vec3::new(
            rng.range(-0.15, 0.15),
            rng.range(0.3, 0.4),
            rng.range(-0.15, 0.15),
        );
        let mut mesh = Mesh::default();
        let mut facet = |corners: [Vec3; 3]| {
            let normal = (corners[1] - corners[0])
                .cross(corners[2] - corners[0])
                .normalize_or_zero();
            let shade = color * (0.45 + 0.55 * normal.y);
            for pos in corners {
                let index = mesh.push_vertex(pos, normal, shade, emissive);
                mesh.indices.push(index);
            }
        };
        for i in 0..n {
            let j = (i + 1) % n;
            facet([bottom[i], bottom[j], top[j]]);
            facet([bottom[i], top[j], top[i]]);
            facet([top[i], top[j], peak]);
        }
        mesh
    }

    /// A thick horn that curls tighter toward its tip, like references 9 and
    /// 17. It has either a row of suckers on the inside of the curl or spots
    /// all over, and sometimes a glowing knob on the tip
    fn tentacle(&self, rng: &mut Rng) -> Mesh {
        let f = &self.flora;
        let bend = rng.range(1.8, 3.0);
        let length = rng.range(3.5, 4.5);
        let steps = 32;
        let mut points = Vec::new();
        let mut radii = Vec::new();
        // The curl turns toward +x. Each step turns more than the last
        let mut pos = -Vec3::Y * 0.3;
        let mut theta = 0.0f32;
        let mut inner = Vec::new();
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            points.push(pos);
            radii.push(0.45 * (1.0 - t).powf(0.7) + 0.04);
            inner.push(Vec3::new(theta.cos(), -theta.sin(), 0.0));
            pos += Vec3::new(theta.sin(), theta.cos(), 0.0) * length / steps as f32;
            theta += bend * (0.5 + 1.5 * t * t) / steps as f32;
        }
        let side = vec![Vec3::Z; points.len()];
        let mut mesh = Mesh::default();
        sweep(&mut mesh, &points, &radii, &side, f.horn, 0.0);
        if rng.next_f32() < 0.5 {
            for i in (4..steps - 3).step_by(2) {
                let r = radii[i];
                let at = points[i] + inner[i] * r * 0.85;
                mesh.append(
                    &ball(r * 0.35, 0.0, f.belly, 0.0),
                    Mat4::from_translation(at),
                );
            }
        } else {
            for _ in 0..14 {
                let i = 2 + rng.below(steps - 6);
                let a = rng.range(0.0, TAU);
                let n = inner[i] * a.cos() + Vec3::Z * a.sin();
                let m = Mat4::from_scale_rotation_translation(
                    Vec3::new(1.0, 0.4, 1.0),
                    Quat::from_rotation_arc(Vec3::Y, n),
                    points[i] + n * radii[i] * 0.9,
                );
                mesh.append(&ball(radii[i] * 0.4, 0.0, f.belly, 0.0), m);
            }
        }
        if rng.next_f32() < 0.4 {
            let tip = *points.last().unwrap();
            mesh.append(&ball(0.12, 0.0, f.iris, GLOW), Mat4::from_translation(tip));
        }
        mesh
    }

    /// A big eye half sunk into a crater floor, looking out of a fleshy
    /// socket. The iris glows and a white glint sits on the pupil
    fn eye(&self) -> Mesh {
        let f = &self.flora;
        let white = Vec3::new(0.97, 0.95, 0.85);
        let pupil = Vec3::new(0.08, 0.08, 0.22);
        let c = Vec2::new(0.0, 0.1);
        let glint = 1.25f32;
        Mesh::merge([
            Profile::new()
                .arc(c, 0.9, -FRAC_PI_2, 0.55, white, 0.0)
                .arc(c, 0.9, 0.55, 1.1, f.iris, GLOW * 0.5)
                .arc(c, 0.9, 1.1, FRAC_PI_2, pupil, 0.0)
                .lathe(ROUND, false),
            torus(0.92, 0.16, 0.1, f.horn, 0.0),
            ball(0.09, 0.0, Vec3::ONE, GLOW).transformed(Mat4::from_translation(Vec3::new(
                0.92 * glint.cos(),
                0.1 + 0.92 * glint.sin(),
                0.0,
            ))),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ore_faces_point_outward() {
        for seed in 0..20 {
            let mesh = Palette::ore(Vec3::ONE, 0.0, &mut Rng::new(seed));
            let center = mesh.positions.iter().sum::<Vec3>() / mesh.positions.len() as f32;
            for (i, tri) in mesh.indices.chunks_exact(3).enumerate() {
                let mid = tri
                    .iter()
                    .map(|&k| mesh.positions[k as usize])
                    .sum::<Vec3>()
                    / 3.0;
                assert!(
                    mesh.normals[tri[0] as usize].dot(mid - center) > 0.0,
                    "facet {i}"
                );
            }
        }
    }
}
