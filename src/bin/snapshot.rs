//! Renders the asteroids for a range of seeds into one grid image, so the
//! effect of a change can be seen at a glance without clicking through the app.
//!
//! cargo run --release --bin snapshot -- [out folder] [first seed] [count] [theme]
//!
//! With a theme name like Nature, only seeds of that theme are drawn.
//! Set NO_OPEN to skip opening the image.
//!
//! Each cell is drawn by the app's own `Realtime` renderer in a hidden
//! window, with the app's default settings and starting camera. So the
//! grid always matches what pressing Generate shows in the app, including
//! lighting and every post effect.

use image::{Rgb, RgbImage};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{WindowAttributes, WindowId};

use star_birbs::ASPECT_RATIO;
use star_birbs::procgen;
use star_birbs::procgen::asteroid::AsteroidParams;
use star_birbs::procgen::place::PropParams;
use star_birbs::procgen::theme::Theme;
use star_birbs::realtime::Realtime;
use star_birbs::settings::Settings;
use star_birbs::utils::gl_window::GlWindow;

/// Pixel size of one grid cell, in the app's aspect ratio
const CELL_W: u32 = 640;
const CELL_H: u32 = (CELL_W as f32 * ASPECT_RATIO) as u32;
const MAX_COLUMNS: u32 = 5;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::PathBuf::from(args.get(1).map_or("target", |s| s.as_str()));
    let first: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let count: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(5);
    let theme = args
        .get(4)
        .map(|name| Theme::from_name(name).expect("unknown theme"));
    let seeds: Vec<u64> = (first..)
        .filter(|&s| theme.is_none_or(|t| Theme::random(s) == t))
        .take(count as usize)
        .collect();

    // GL needs a window, so render once the event loop hands one over
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop
        .run_app(&mut Snapshot { seeds, out })
        .expect("event loop failed");
}

struct Snapshot {
    seeds: Vec<u64>,
    out: std::path::PathBuf,
}

impl ApplicationHandler<()> for Snapshot {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = WindowAttributes::default().with_visible(false);
        let gl_window = GlWindow::new(event_loop, attributes);
        let path = self.render_grid(&gl_window.gl);
        event_loop.exit();

        if std::env::var_os("NO_OPEN").is_none()
            && let Err(e) = std::process::Command::new("open").arg(&path).status()
        {
            eprintln!("Could not open the image: {e}");
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

impl Snapshot {
    /// Draws every seed into a grid cell and saves the grid
    fn render_grid(&self, gl: &glow::Context) -> std::path::PathBuf {
        // Same startup as the app in main.rs, but without the sun disc
        let mut settings = Settings::new();
        settings.sun.show = false;
        let mut realtime = Realtime::new();
        realtime.init_gl(gl, &settings);

        std::fs::create_dir_all(&self.out).expect("could not make the output folder");
        let cell_path = self.out.join("snapshot-cell.png");
        let columns = (self.seeds.len() as u32).min(MAX_COLUMNS);
        let rows = (self.seeds.len() as u32).div_ceil(columns);
        let mut grid = RgbImage::new(columns * CELL_W, rows * CELL_H);

        // Procgen is most of the time and needs no GL, so every seed builds
        // on its own thread and only the upload and draw stay on this one
        let generated: Vec<_> = std::thread::scope(|scope| {
            let handles: Vec<_> = self
                .seeds
                .iter()
                .map(|&seed| {
                    scope.spawn(move || {
                        let props = PropParams::default().with_seed(seed);
                        let params = AsteroidParams::random(seed, props.theme);
                        procgen::generate(seed, &params, &props)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });

        for (i, (&seed, generated)) in self.seeds.iter().zip(generated).enumerate() {
            realtime.upload_generated(gl, generated);
            // Same path as the Save Image button
            realtime.save_viewport_image(
                gl,
                CELL_W as i32,
                CELL_H as i32,
                &cell_path.to_string_lossy(),
            );
            let cell = image::open(&cell_path)
                .expect("could not read the rendered cell")
                .to_rgb8();
            let (x, y) = ((i as u32 % columns) * CELL_W, (i as u32 / columns) * CELL_H);
            image::imageops::replace(&mut grid, &cell, x as i64, y as i64);
            // A lone seed is a clean picture with no label
            if self.seeds.len() > 1 {
                draw_number(&mut grid, x + 12, y + 12, seed);
            }
        }
        realtime.finish(gl);
        let _ = std::fs::remove_file(&cell_path);

        let path = self.out.join("asteroid-grid.png");
        grid.save(&path).expect("could not save the grid image");
        let (first, last) = (self.seeds[0], self.seeds[self.seeds.len() - 1]);
        println!("Saved seeds {first} to {last} in {}", path.display());
        path
    }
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
