pub mod asteroid;
pub mod mesh;
pub mod noise;
pub mod palette;
pub mod pipes;
pub mod place;
pub mod props;
pub mod shapes;
pub mod smooth;
pub mod sphere;
pub mod theme;

use glam::{Mat4, Vec3};

use asteroid::{AsteroidParams, AsteroidShape};
use mesh::{Instance, Mesh};
use noise::Rng;
use palette::Palette;
use pipes::Pipes;
use place::PropParams;
use props::Kind;

/// Everything the CPU builds for one seed, ready to upload
pub struct Generated {
    pub asteroid: Mesh,
    /// One mesh per prop archetype, with its instances
    pub props: Vec<(Mesh, Vec<Instance>)>,
    /// Dark space color that contrasts with the rock
    pub background: Vec3,
}

pub fn generate(seed: u64, params: &AsteroidParams, prop_params: &PropParams) -> Generated {
    let mut shape = AsteroidShape::new(seed, params, prop_params.theme);
    // Placement paints resource patches, so it runs before the mesh is built
    let sites = place::place(&mut shape, prop_params, seed ^ 0xD0_3E);
    let asteroid = shape.build_mesh();

    let mut rng = Rng::new(seed ^ 0xC0_10_25);
    let palette = Palette::random(&mut rng, shape.rock_color(), shape.rim_color());
    // Tints draw from their own stream so they never move a prop
    let mut tint_rng = Rng::new(seed ^ 0x7111_7111);
    let mut props = Vec::new();
    for kind in Kind::ALL {
        let instances: Vec<Instance> = sites
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| Instance {
                transform: s.transform,
                tint: kind.random_tint(&mut tint_rng),
            })
            .collect();
        if !instances.is_empty() {
            props.push((palette.build(kind, &mut rng), instances));
        }
    }
    if prop_params.pipes {
        let pipes = Pipes::build(&shape, &sites, palette.pipe, palette.accent);
        props.push((pipes, vec![Instance::plain(Mat4::IDENTITY)]));
    }

    Generated {
        background: shape.space_color(),
        asteroid,
        props,
    }
}
