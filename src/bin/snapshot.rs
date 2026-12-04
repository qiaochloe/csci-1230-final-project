//! Renders the asteroids for a range of seeds into grid images, so the
//! effect of a procgen change can be seen at a glance without the app.
//! It writes two grids into the output folder. `asteroid-grid-toon.png`
//! has two hard bands like the target look and `asteroid-grid-smooth.png`
//! has smooth diffuse shading, which shows the shape better.
//!
//! cargo run --release --bin snapshot -- [out folder] [first seed] [count] [theme]
//!
//! With a theme name like Nature, only seeds of that theme are drawn.
//! Set NO_OPEN to skip opening the images.
//!
//! Both grids open in the default image viewer when done.
//!
//! Each seed goes through `procgen::generate` with
//! `AsteroidParams::random(seed)` and `PropParams::default().with_seed(seed)`, the same as
//! pressing Generate in the app, so buildings and pipes are drawn too.

use glam::{Mat3, Mat4, Vec3};
use image::{Rgb, RgbImage};
use star_birbs::procgen::asteroid::AsteroidParams;
use star_birbs::procgen::mesh::Mesh;
use star_birbs::procgen::place::PropParams;
use star_birbs::procgen::theme::Theme;
use star_birbs::procgen::{self, Generated};

/// Pixel size of one grid cell. Big enough to make out buildings
const CELL: u32 = 640;
const COLUMNS: u32 = 6;
/// Half the world-space width shown in a cell. Fixed so sizes compare
const VIEW_HALF_WIDTH: f32 = 7.5;
const BACKGROUND: [u8; 3] = [18, 20, 40];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::Path::new(args.get(1).map_or("target", |s| s.as_str()));
    let first: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let count: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(30);

    let theme = args.get(4).map(|name| {
        *Theme::ALL
            .iter()
            .find(|t| t.name().eq_ignore_ascii_case(name))
            .expect("unknown theme")
    });
    let seeds: Vec<u64> = (first..)
        .filter(|&s| theme.is_none_or(|t| Theme::random(s) == t))
        .take(count as usize)
        .collect();
    let last = *seeds.last().unwrap();

    // Seeds are independent, so build and draw them on all cores
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let cells: Vec<(u64, [RgbImage; 2])> = std::thread::scope(|scope| {
        seeds
            .chunks(seeds.len().div_ceil(threads).max(1))
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|&seed| {
                            let params = AsteroidParams::random(seed);
                            let generated = procgen::generate(
                                seed,
                                &params,
                                &PropParams::default().with_seed(seed),
                            );
                            (seed, render(&generated))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .collect()
    });

    std::fs::create_dir_all(out).expect("could not make the output folder");
    let rows = (count as u32).div_ceil(COLUMNS);
    let mut paths = Vec::new();
    for (style, name) in ["toon", "smooth"].iter().enumerate() {
        let mut grid = RgbImage::from_pixel(COLUMNS * CELL, rows * CELL, Rgb(BACKGROUND));
        for (i, (seed, images)) in cells.iter().enumerate() {
            let (x, y) = ((i as u32 % COLUMNS) * CELL, (i as u32 / COLUMNS) * CELL);
            image::imageops::replace(&mut grid, &images[style], x as i64, y as i64);
            draw_number(&mut grid, x + 12, y + 12, *seed);
        }
        let path = out.join(format!("asteroid-grid-{name}.png"));
        grid.save(&path).expect("could not save the grid image");
        println!("Saved seeds {first} to {last} in {}", path.display());
        paths.push(path);
    }

    // Opens the grids in the default image viewer on macOS
    if std::env::var_os("NO_OPEN").is_some() {
        return;
    }
    if let Err(e) = std::process::Command::new("open").args(&paths).status() {
        eprintln!("Could not open the images: {e}");
    }
}

/// Draws the asteroid and every prop instance with an orthographic camera
/// looking slightly down. Returns a toon image with two bands and a smooth
/// image
fn render(generated: &Generated) -> [RgbImage; 2] {
    let background = Rgb(generated.background.to_array().map(|c| (c * 255.0) as u8));
    let mut target = Target {
        toon: RgbImage::from_pixel(CELL, CELL, background),
        smooth: RgbImage::from_pixel(CELL, CELL, background),
        depth: vec![f32::NEG_INFINITY; (CELL * CELL) as usize],
        // Shadow tint from the rock, shifted toward the background hue
        shade: generated.shape.shade_color(),
    };
    target.draw(&generated.asteroid, Mat4::IDENTITY, Vec3::ONE);
    for (mesh, instances) in &generated.props {
        for instance in instances {
            target.draw(mesh, instance.transform, instance.tint);
        }
    }
    [target.toon, target.smooth]
}

/// Both images share one depth buffer
struct Target {
    toon: RgbImage,
    smooth: RgbImage,
    depth: Vec<f32>,
    shade: Vec3,
}

impl Target {
    /// Rasterizes `mesh` placed by `transform`
    fn draw(&mut self, mesh: &Mesh, transform: Mat4, tint: Vec3) {
        // Same direction as the app's starting camera at (0, 5, 16)
        let forward = -Vec3::new(0.0, 5.0, 16.0).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let view = Mat3::from_cols(right, up, -forward).transpose();
        let sun = Vec3::new(0.5, 0.6, 0.62).normalize();
        let normal_matrix = Mat3::from_mat4(transform).inverse().transpose();

        let size = CELL as f32;
        let scale = size / (2.0 * VIEW_HALF_WIDTH);
        let screen: Vec<Vec3> = mesh
            .positions
            .iter()
            .map(|&p| {
                let v = view * transform.transform_point3(p);
                Vec3::new(size / 2.0 + v.x * scale, size / 2.0 - v.y * scale, v.z)
            })
            .collect();

        for tri in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| i as usize);
            let (pa, pb, pc) = (screen[a], screen[b], screen[c]);

            // Signed area in screen space. Y points down, so front faces
            // are negative
            let area = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
            if area >= 0.0 {
                continue;
            }

            let min_x = pa.x.min(pb.x).min(pc.x).floor().max(0.0) as u32;
            let max_x = pa.x.max(pb.x).max(pc.x).ceil().min(size - 1.0) as u32;
            let min_y = pa.y.min(pb.y).min(pc.y).floor().max(0.0) as u32;
            let max_y = pa.y.max(pb.y).max(pc.y).ceil().min(size - 1.0) as u32;

            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w0 = ((pc.x - pb.x) * (py - pb.y) - (pc.y - pb.y) * (px - pb.x)) / area;
                    let w1 = ((pa.x - pc.x) * (py - pc.y) - (pa.y - pc.y) * (px - pc.x)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }

                    let z = w0 * pa.z + w1 * pb.z + w2 * pc.z;
                    let i = (y * CELL + x) as usize;
                    if z <= self.depth[i] {
                        continue;
                    }
                    self.depth[i] = z;

                    let lerp3 = |v: &[Vec3]| w0 * v[a] + w1 * v[b] + w2 * v[c];
                    let normal = (normal_matrix * lerp3(&mesh.normals)).normalize();
                    let color = lerp3(&mesh.colors) * tint;
                    let emissive =
                        w0 * mesh.emissive[a] + w1 * mesh.emissive[b] + w2 * mesh.emissive[c];

                    // Glowing parts ignore the light so they read as lit up
                    let ndl = normal.dot(sun);
                    let (band, diffuse) = if emissive > 0.0 {
                        (Vec3::ONE, Vec3::ONE)
                    } else {
                        (
                            if ndl > 0.15 { Vec3::ONE } else { self.shade },
                            self.shade.lerp(Vec3::ONE, ndl.max(0.0)),
                        )
                    };
                    self.toon.put_pixel(x, y, to_rgb(color * band));
                    self.smooth.put_pixel(x, y, to_rgb(color * diffuse));
                }
            }
        }
    }
}

fn to_rgb(color: Vec3) -> Rgb<u8> {
    let c = color.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
    Rgb([c.x as u8, c.y as u8, c.z as u8])
}

/// 3 by 5 pixel digits, one row per entry, high bit on the left
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

/// Writes `n` in white block digits with its top left corner at (x, y)
fn draw_number(image: &mut RgbImage, x: u32, y: u32, n: u64) {
    const PIXEL: u32 = 6;
    for (k, ch) in n.to_string().bytes().enumerate() {
        let glyph = DIGITS[(ch - b'0') as usize];
        let left = x + k as u32 * 4 * PIXEL;
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) == 0 {
                    continue;
                }
                for dy in 0..PIXEL {
                    for dx in 0..PIXEL {
                        let (px, py) = (left + col * PIXEL + dx, y + row as u32 * PIXEL + dy);
                        if px < image.width() && py < image.height() {
                            image.put_pixel(px, py, Rgb([255, 255, 255]));
                        }
                    }
                }
            }
        }
    }
}
