//! A theme gives each asteroid its own character, like a busy outpost, a
//! mining rock full of gems, an overgrown garden or a lava world. It sets
//! how many of each prop the placer tries to put down

use super::noise::Rng;
use super::props::Kind;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Outpost,
    Mining,
    Nature,
    Fiery,
    Bare,
}

/// How many of each prop a theme asks for. Counts are ranges rolled per
/// seed and the multipliers scale the density slider
pub struct Recipe {
    /// Chance of a dock on a lobe tip or crater floor
    pub dock: f32,
    /// Chance of a big hatch on a crater floor the dock left free
    pub hatch: f32,
    pub thrusters: (u32, u32),
    /// Thrusters spread all over the body at high density, for the spiky
    /// ball look of references 3 and 16
    pub spiky: bool,
    pub patches: (u32, u32),
    /// Chance a resource patch holds a hex grid of extractors instead of one
    pub grid: f32,
    /// A big eye and horns growing out of craters
    pub crater_life: bool,
    /// Multiplies the number of hub clusters
    pub hubs: f32,
    /// Multiplies the number of solar groups
    pub solar: f32,
    /// Plant clumps with tufts around them
    pub plants: (u32, u32),
    /// Multiplies the number of buildings grown off existing ones
    pub grow: f32,
    /// What grows off existing buildings
    pub grow_kinds: &'static [Kind],
}

impl Theme {
    pub const ALL: [Theme; 5] = [
        Theme::Outpost,
        Theme::Mining,
        Theme::Nature,
        Theme::Fiery,
        Theme::Bare,
    ];

    /// Rolled from `seed`. Outposts are the most common
    pub fn random(seed: u64) -> Self {
        let roll = Rng::new(seed ^ 0x7E3E_7E3E).next_f32();
        match roll {
            r if r < 0.3 => Theme::Outpost,
            r if r < 0.5 => Theme::Mining,
            r if r < 0.7 => Theme::Nature,
            r if r < 0.85 => Theme::Fiery,
            _ => Theme::Bare,
        }
    }

    /// The theme called `name`, ignoring case
    pub fn from_name(name: &str) -> Option<Self> {
        Theme::ALL
            .into_iter()
            .find(|t| t.name().eq_ignore_ascii_case(name))
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Outpost => "Outpost",
            Theme::Mining => "Mining",
            Theme::Nature => "Nature",
            Theme::Fiery => "Fiery",
            Theme::Bare => "Bare",
        }
    }

    pub fn recipe(self) -> Recipe {
        match self {
            Theme::Outpost => Recipe {
                dock: 0.9,
                hatch: 0.6,
                thrusters: (1, 2),
                spiky: true,
                patches: (0, 1),
                grid: 0.2,
                crater_life: false,
                hubs: 1.0,
                solar: 1.0,
                plants: (0, 0),
                grow: 1.0,
                grow_kinds: &[
                    Kind::Silo,
                    Kind::Tank,
                    Kind::Extractor,
                    Kind::Solar,
                    Kind::Jar,
                    Kind::Hatch,
                ],
            },
            Theme::Mining => Recipe {
                dock: 0.3,
                hatch: 0.3,
                thrusters: (0, 1),
                spiky: false,
                patches: (3, 5),
                grid: 0.6,
                crater_life: false,
                hubs: 0.5,
                solar: 0.5,
                plants: (0, 0),
                grow: 0.6,
                grow_kinds: &[Kind::Extractor, Kind::Extractor, Kind::Tank],
            },
            Theme::Nature => Recipe {
                dock: 0.15,
                hatch: 0.0,
                thrusters: (0, 0),
                spiky: false,
                patches: (0, 1),
                grid: 0.0,
                crater_life: true,
                hubs: 0.3,
                solar: 0.3,
                plants: (8, 14),
                grow: 0.8,
                grow_kinds: &[
                    Kind::Bush,
                    Kind::Berry,
                    Kind::Shroom,
                    Kind::Tuft,
                    Kind::Tuft,
                    Kind::Sprig,
                ],
            },
            Theme::Fiery => Recipe {
                dock: 0.4,
                hatch: 0.7,
                thrusters: (1, 2),
                spiky: true,
                patches: (0, 1),
                grid: 0.0,
                crater_life: false,
                hubs: 0.6,
                solar: 0.0,
                plants: (0, 0),
                grow: 0.5,
                grow_kinds: &[Kind::Silo, Kind::Tank, Kind::Silo, Kind::Jar, Kind::Hatch],
            },
            Theme::Bare => Recipe {
                dock: 0.0,
                hatch: 0.0,
                thrusters: (0, 0),
                spiky: false,
                patches: (0, 0),
                grid: 0.0,
                crater_life: false,
                hubs: 0.0,
                solar: 0.0,
                plants: (0, 0),
                grow: 0.0,
                grow_kinds: &[],
            },
        }
    }
}
