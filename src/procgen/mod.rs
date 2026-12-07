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
    /// Dark purple space color behind the asteroid
    pub background: Vec3,
    /// Color of the toon shadow band on this asteroid, in sRGB
    pub shade: Vec3,
}

impl Generated {
    /// Radius around the origin of the bare asteroid, and of the asteroid
    /// with every prop on it. Both bound the scene for any spin about the
    /// origin
    pub fn bounding_radii(&self) -> (f32, f32) {
        let asteroid = self.asteroid.radius();
        let mut scene = asteroid;
        for (mesh, instances) in &self.props {
            let r = mesh.radius();
            for instance in instances {
                let m = instance.transform;
                // The largest axis scale bounds how far the mesh can reach
                let scale = m
                    .x_axis
                    .truncate()
                    .length()
                    .max(m.y_axis.truncate().length())
                    .max(m.z_axis.truncate().length());
                scene = scene.max(m.w_axis.truncate().length() + r * scale);
            }
        }
        (asteroid, scene)
    }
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
        shade: shape.shade_color(),
        asteroid,
        props,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounding_radii_contain_every_vertex() {
        let seed = 7;
        let props = PropParams::default().with_seed(seed);
        let generated = generate(seed, &AsteroidParams::random(seed, props.theme), &props);
        let (asteroid, scene) = generated.bounding_radii();
        assert!(asteroid > 1.0);
        assert!(scene >= asteroid);
        for (mesh, instances) in &generated.props {
            for instance in instances {
                for &p in &mesh.positions {
                    let world = instance.transform.transform_point3(p);
                    assert!(world.length() <= scene + 1e-3);
                }
            }
        }
    }
}
