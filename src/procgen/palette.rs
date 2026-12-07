//! Colors shared by every building and plant on one asteroid

use glam::Vec3;

use super::noise::Rng;

/// Colors shared by every building on one asteroid, so the base reads as
/// one faction that contrasts with the rock
pub struct Palette {
    pub body: Vec3,
    pub skirt: Vec3,
    pub accent: Vec3,
    pub glow: Vec3,
    pub lights: Vec3,
    pub pipe: Vec3,
    pub flora: Flora,
}

const BODIES: [Vec3; 3] = [
    Vec3::new(0.98, 0.88, 0.70), // cream
    Vec3::new(0.95, 0.93, 0.88), // warm white
    Vec3::new(0.70, 0.88, 0.80), // mint
];
const ACCENTS: [Vec3; 3] = [
    Vec3::new(1.00, 0.55, 0.20), // orange
    Vec3::new(0.95, 0.35, 0.30), // coral
    Vec3::new(0.15, 0.70, 0.70), // teal
];
/// Colors for the plants and creatures on one asteroid. Each set comes
/// from a reference, so the parts always go together
#[derive(Clone, Copy)]
pub struct Flora {
    /// Bushes and mushroom caps
    pub leaf: Vec3,
    /// Berries, flower centers and cap spots
    pub fruit: Vec3,
    /// Grass blades and stems
    pub grass: Vec3,
    /// Horn skin and the eye socket
    pub horn: Vec3,
    /// Suckers and spots on horns
    pub belly: Vec3,
    /// Glowing eye iris and horn tips
    pub iris: Vec3,
}

const FLORAS: [Flora; 5] = [
    // Green bushes with red berries and yellow horns, like reference 9
    Flora {
        leaf: Vec3::new(0.30, 0.68, 0.36),
        fruit: Vec3::new(0.92, 0.28, 0.32),
        grass: Vec3::new(0.55, 0.85, 0.40),
        horn: Vec3::new(0.92, 0.85, 0.30),
        belly: Vec3::new(1.00, 0.58, 0.22),
        iris: Vec3::new(0.30, 0.80, 1.00),
    },
    // Ochre caps with salmon spots, like reference 18
    Flora {
        leaf: Vec3::new(0.85, 0.62, 0.28),
        fruit: Vec3::new(0.95, 0.48, 0.38),
        grass: Vec3::new(0.95, 0.80, 0.52),
        horn: Vec3::new(0.62, 0.36, 0.22),
        belly: Vec3::new(1.00, 0.78, 0.45),
        iris: Vec3::new(1.00, 0.70, 0.30),
    },
    // Slate blue leaves with pale grass, like reference 27
    Flora {
        leaf: Vec3::new(0.42, 0.55, 0.66),
        fruit: Vec3::new(1.00, 0.52, 0.70),
        grass: Vec3::new(0.78, 0.95, 1.00),
        horn: Vec3::new(0.20, 0.52, 0.55),
        belly: Vec3::new(0.80, 0.96, 0.90),
        iris: Vec3::new(1.00, 0.45, 0.75),
    },
    // Lime leaves and dark spotted horns with a glowing tip, like
    // references 17 and 19
    Flora {
        leaf: Vec3::new(0.64, 0.84, 0.30),
        fruit: Vec3::new(1.00, 0.60, 0.25),
        grass: Vec3::new(0.32, 0.70, 0.35),
        horn: Vec3::new(0.24, 0.36, 0.22),
        belly: Vec3::new(0.55, 0.75, 0.42),
        iris: Vec3::new(0.70, 1.00, 0.40),
    },
    // Pink alien coral with purple horns
    Flora {
        leaf: Vec3::new(0.92, 0.45, 0.68),
        fruit: Vec3::new(1.00, 0.88, 0.35),
        grass: Vec3::new(0.70, 0.50, 0.95),
        horn: Vec3::new(0.50, 0.30, 0.75),
        belly: Vec3::new(1.00, 0.62, 0.80),
        iris: Vec3::new(0.35, 1.00, 0.90),
    },
];
/// Accents closer than this to the rock blend into it
const MIN_CONTRAST: f32 = 0.45;
/// Slate blue metal for skirts and pipes, like the references
const METAL: Vec3 = Vec3::new(0.45, 0.55, 0.68);
const GLOWS: [Vec3; 2] = [
    Vec3::new(0.30, 0.90, 1.00), // cyan
    Vec3::new(1.00, 0.85, 0.40), // warm yellow
];
/// Pipe colors from the references. Blue, purple, teal and red
const PIPES: [Vec3; 4] = [
    Vec3::new(0.30, 0.45, 0.85),
    Vec3::new(0.55, 0.35, 0.80),
    Vec3::new(0.15, 0.60, 0.65),
    Vec3::new(0.80, 0.25, 0.30),
];

impl Palette {
    pub fn random(rng: &mut Rng, rock: Vec3, rim: Vec3) -> Self {
        let body = rng.pick(&BODIES);
        let glow = rng.pick(&GLOWS);
        // The accent follows the rock's rim hue so each asteroid gets its
        // own scheme, like orange bands on salmon rock. Only accents that
        // contrast with the rock count
        let contrasting: Vec<Vec3> = ACCENTS
            .iter()
            .copied()
            .filter(|a| a.distance(rock) > MIN_CONTRAST)
            .collect();
        let accent = contrasting
            .iter()
            .copied()
            .min_by(|a, b| a.distance(rim).total_cmp(&b.distance(rim)))
            .unwrap_or_else(|| rng.pick_far(&ACCENTS, 2, |c| c.distance(rock)));
        // Pipes and plants are one of the two farthest from the rock so they
        // never blend into it
        let pipe = rng.pick_far(&PIPES, 2, |c| c.distance(rock));
        let flora = rng.pick_far(&FLORAS, 2, |f| f.leaf.distance(rock));
        Palette {
            body,
            skirt: METAL,
            accent,
            glow,
            lights: Vec3::new(1.0, 0.95, 0.75),
            pipe,
            flora,
        }
    }
}
