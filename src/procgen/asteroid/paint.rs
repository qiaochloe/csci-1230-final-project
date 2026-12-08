//! Rock colors and paint. Each seed picks a color scheme, and each vertex
//! gets a base color plus a crisp painted layer for craters, spots, crust
//! holes, terraces and resource patches

use glam::Vec3;

use super::{AsteroidShape, TERRACE_RISER};
use crate::procgen::noise::{Rng, fbm};
use crate::procgen::smooth::smoothstep;
use crate::procgen::theme::Theme;

/// One color scheme per seed, curated from the references. The body
/// covers most of the rock and the second color, a harmonious partner
/// like teal under pink, covers the core, brim, terrace stripes or spots.
/// The shade tints the toon shadow band toward the background hue. The
/// rim is warm and paints crater rims. Space is the dark purple background
#[derive(Clone, Copy)]
pub(super) struct RockColor {
    body: Vec3,
    second: Vec3,
    shade: Vec3,
    rim: Vec3,
    space: Vec3,
}

const fn rgb(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

/// Dark purple of space, behind every asteroid
const SPACE: Vec3 = rgb(0.09, 0.04, 0.15);

#[rustfmt::skip]
pub(super) const ROCK_COLORS: [RockColor; 10] = [
    // 0 pink and teal, references 39 and 42
    RockColor { body: rgb(0.88, 0.40, 0.62), second: rgb(0.20, 0.62, 0.58), shade: rgb(0.40, 0.30, 0.55), rim: rgb(1.00, 0.78, 0.55), space: SPACE },
    // 1 gold and cobalt, reference 40
    RockColor { body: rgb(0.96, 0.72, 0.25), second: rgb(0.22, 0.40, 0.85), shade: rgb(0.25, 0.40, 0.75), rim: rgb(1.00, 0.92, 0.60), space: SPACE },
    // 2 lavender and mint, references 1 and 2
    RockColor { body: rgb(0.66, 0.56, 0.92), second: rgb(0.50, 0.88, 0.72), shade: rgb(0.45, 0.35, 0.70), rim: rgb(1.00, 0.75, 0.85), space: SPACE },
    // 3 violet and orange, reference 7
    RockColor { body: rgb(0.52, 0.30, 0.75), second: rgb(1.00, 0.55, 0.25), shade: rgb(0.50, 0.35, 0.75), rim: rgb(1.00, 0.80, 0.40), space: SPACE },
    // 4 orange and teal, reference 5
    RockColor { body: rgb(0.95, 0.55, 0.28), second: rgb(0.18, 0.45, 0.50), shade: rgb(0.35, 0.40, 0.65), rim: rgb(1.00, 0.85, 0.45), space: SPACE },
    // 5 crimson and slate, references 20 and 33
    RockColor { body: rgb(0.78, 0.22, 0.28), second: rgb(0.55, 0.62, 0.72), shade: rgb(0.55, 0.15, 0.50), rim: rgb(1.00, 0.55, 0.30), space: SPACE },
    // 6 pale blue and crimson, references 22 and 38
    RockColor { body: rgb(0.62, 0.70, 0.78), second: rgb(0.85, 0.30, 0.35), shade: rgb(0.40, 0.20, 0.40), rim: rgb(1.00, 0.85, 0.65), space: SPACE },
    // 7 terracotta and olive, reference 19
    RockColor { body: rgb(0.80, 0.45, 0.38), second: rgb(0.45, 0.40, 0.18), shade: rgb(0.35, 0.45, 0.20), rim: rgb(1.00, 0.60, 0.60), space: SPACE },
    // 8 green and forest, reference 21
    RockColor { body: rgb(0.56, 0.82, 0.56), second: rgb(0.12, 0.45, 0.30), shade: rgb(0.15, 0.50, 0.45), rim: rgb(0.90, 0.95, 0.55), space: SPACE },
    // 9 slate and coral, reference 18
    RockColor { body: rgb(0.50, 0.55, 0.64), second: rgb(0.92, 0.50, 0.40), shade: rgb(0.32, 0.55, 0.55), rim: rgb(1.00, 0.60, 0.40), space: SPACE },
];

/// Largest hue jitter in radians, about 8 degrees
const HUE_JITTER: f32 = 0.14;

impl RockColor {
    /// Schemes that suit each theme, as indices into `ROCK_COLORS`. Fiery
    /// rocks look best against lava and nature rocks look grown
    fn schemes(theme: Theme) -> &'static [usize] {
        match theme {
            Theme::Fiery => &[3, 5, 6, 9],
            Theme::Nature => &[0, 1, 2, 7, 8],
            _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        }
    }

    /// One hue rotation by `angle` for every color keeps the harmony while
    /// no two seeds match exactly. `value` scales the body and second color
    fn jitter(self, angle: f32, value: f32) -> Self {
        RockColor {
            body: Self::rotate_hue(self.body * value, angle),
            second: Self::rotate_hue(self.second * value, angle),
            rim: Self::rotate_hue(self.rim, angle),
            shade: Self::rotate_hue(self.shade, angle),
            space: self.space,
        }
    }

    /// Rotates `c` by `angle` around the gray axis, which shifts its hue and
    /// keeps its brightness. Rodrigues' rotation formula
    fn rotate_hue(c: Vec3, angle: f32) -> Vec3 {
        let k = Vec3::ONE.normalize();
        let (sin, cos) = angle.sin_cos();
        (c * cos + k.cross(c) * sin + k * k.dot(c) * (1.0 - cos)).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

/// Emissive on crater rims. Low so it lifts the shadow side without bloom
const RIM_GLOW: f32 = 0.3;

/// Lava core colors. Yellow blobs glow brighter than the orange base
const LAVA: Vec3 = rgb(1.0, 0.45, 0.10);

const LAVA_HOT: Vec3 = rgb(1.0, 0.85, 0.30);

impl AsteroidShape {
    /// Picks a color scheme that suits `theme` and jitters its hue and
    /// value. Also rolls the noise seed
    pub(super) fn pick_color(&mut self, theme: Theme, rng: &mut Rng) {
        let color = ROCK_COLORS[rng.pick(RockColor::schemes(theme))];
        self.noise_seed = rng.next_u64() as u32;
        let angle = rng.range(-HUE_JITTER, HUE_JITTER);
        let value = rng.range(0.95, 1.05);
        self.color = color.jitter(angle, value);
    }

    /// Dark purple background color of space
    pub fn space_color(&self) -> Vec3 {
        self.color.space
    }

    /// Shadow band tint for this seed, multiplied into the lit color
    pub fn shade_color(&self) -> Vec3 {
        self.color.shade
    }

    /// The saturated rock color for this seed
    pub fn rock_color(&self) -> Vec3 {
        self.color.body
    }

    /// The warm rim color for this seed
    pub fn rim_color(&self) -> Vec3 {
        self.color.rim
    }

    /// Rock paint along `dir`. Crater floors take the shadow hue, crater
    /// rims the rim color, and the core, brim, terrace stripes and some
    /// spots the second color.
    ///
    /// Each hard edged region is a layer with a signed field that is
    /// positive inside. Layers stack bottom to top. The vertex keeps the
    /// topmost layer it is near as its paint, and everything under that as
    /// its color, so the shader can cut a crisp edge between the two
    pub(super) fn paint(&self, dir: Vec3) -> Paint {
        let c = self.color;
        let crust = self.params.crust > 0.0;
        let lava = self.has_lava();
        // Rocks with no crust or terrace get the second color on their
        // spots so every rock shows two tones
        let spot_color = if !crust && self.terrace.is_none() {
            Ink::Color(c.second)
        } else {
            Ink::Darken(0.8)
        };

        let mut layers: Vec<Layer> = Vec::new();
        if self.terrace.is_some() {
            layers.push(Layer::new(|d| self.terrace_field(d), Ink::Color(c.second)));
        }
        let core_layer = layers.len();
        if crust {
            let core_color = if lava { LAVA } else { c.second };
            layers.push(Layer::new(|d| self.core_field(d), Ink::Color(core_color)));
            if self.params.brim > 0.0 {
                layers.push(Layer::new(|d| 1.5 - self.brim_x(d), Ink::Color(c.second)));
            }
        }
        let hot_layer = layers.len();
        if lava {
            layers.push(Layer::new(|d| self.hot_field(d), Ink::Color(LAVA_HOT)));
        }
        layers.push(Layer::new(|d| self.spots_field(d), spot_color));
        layers.push(Layer::new(
            |d| self.patches_field(d),
            Ink::Color(c.body * 0.7),
        ));
        let rim_layer = layers.len();
        layers.push(Layer::new(|d| self.rims_field(d), Ink::Color(c.rim)));
        // Crater floors are a very dark shadow tone so the tubes read as deep holes
        let floor_layer = layers.len();
        layers.push(Layer::new(
            |d| self.floors_field(d),
            Ink::Color(c.body * c.shade * 0.5),
        ));

        let masks: Vec<f32> = layers.iter().map(|layer| layer.mask(dir)).collect();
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
        let shade = 1.0 - 0.3 * 0.8 * self.contact(dir);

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

    /// Positive where the core shows through crust holes, except where the
    /// brim covers it
    fn core_field(&self, dir: Vec3) -> f32 {
        (-self.crust_noise(dir)).min(self.brim_x(dir) - 1.5)
    }

    /// Mottled yellow blobs on the orange lava base
    fn hot_field(&self, dir: Vec3) -> f32 {
        (fbm(dir * 6.0, 2, self.noise_seed.wrapping_add(31)) - 0.12).min(self.core_field(dir))
    }

    /// Positive inside a painted spot. Noise on the spot distance makes a
    /// wobbly painted outline. Every spot shares one noise sample, since
    /// spots sit in different places and still get different outlines
    fn spots_field(&self, dir: Vec3) -> f32 {
        let wobble = 0.6 * fbm(dir * 14.0, 2, self.noise_seed.wrapping_add(50));
        self.spots.iter().fold(f32::NEG_INFINITY, |f, spot| {
            f.max((0.975 - spot.x(dir) - wobble) * spot.angle)
        })
    }

    /// Positive inside a resource patch. Resource paint stays on rock where
    /// a patch overlaps lava
    fn patches_field(&self, dir: Vec3) -> f32 {
        let f = self.patches.iter().fold(f32::NEG_INFINITY, |f, spot| {
            f.max((0.95 - spot.x(dir)) * spot.angle)
        });
        if self.has_lava() {
            f.min(-self.core_field(dir))
        } else {
            f
        }
    }

    /// Positive on a crater rim. The rim color covers the whole raised bump
    /// so it reads as a thick ring
    fn rims_field(&self, dir: Vec3) -> f32 {
        self.craters.iter().fold(f32::NEG_INFINITY, |f, crater| {
            let x = crater.x(dir);
            f.max((x - 0.98).min(1.3 - x) * crater.spot.angle)
        })
    }

    /// Positive on a crater floor
    fn floors_field(&self, dir: Vec3) -> f32 {
        self.craters.iter().fold(f32::NEG_INFINITY, |f, crater| {
            f.max((0.95 - crater.x(dir)) * crater.spot.angle)
        })
    }

    /// From 0 to 1 in the soft dark ring that hugs each building base
    fn contact(&self, dir: Vec3) -> f32 {
        let mut contact: f32 = 0.0;
        for pad in &self.pads {
            let x = pad.spot.x(dir);
            contact = contact.max(smoothstep(0.8, 1.0, x) * (1.0 - smoothstep(1.0, 1.35, x)));
        }
        contact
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
}

/// Rock paint for one vertex. The shader shows `paint` where the
/// interpolated `mask` passes 0.5 and `under` elsewhere
pub(super) struct Paint {
    pub(super) under: Vec3,
    pub(super) paint: Vec3,
    pub(super) mask: f32,
    pub(super) emissive: f32,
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

    /// Paint mask along unit `dir`, 0.5 on the field's zero line. Dividing
    /// by the gradient turns any field into an angle from its edge, so one
    /// ramp width works for cosines, noise and crater radii alike
    fn mask(&self, dir: Vec3) -> f32 {
        const EPS: f32 = 1e-3;
        let field = &self.field;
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
}

/// Width in radians over which a paint mask ramps from 0 to 1. About 2.5
/// icosphere edges, so the triangles on an edge see a linear mask and
/// agree on which layer is on top
const PAINT_RAMP: f32 = 0.045;
