use crate::raytrace::job::{Job, Outcome};
use ray::config::{Canvas, Config};
use ray::film::Film;
use ray::scene::data::SceneCameraData;
use std::path::Path;

/// The Raytraced Render window, plus whatever render is in flight
#[derive(Default)]
pub struct RaytraceViewer {
    job: Option<Job>,
    /// Kept after the render finishes so the image can be saved
    rendered: Option<Film>,
    texture: Option<egui::TextureHandle>,
    status: String,
    open: bool,
}

impl RaytraceViewer {
    /// Starts a render of `scene_path` from where the camera is now, replacing
    /// any render already running
    pub fn start(
        &mut self,
        scene_path: String,
        camera: SceneCameraData,
        config: Config,
        canvas: Canvas,
    ) {
        if let Some(job) = &self.job {
            job.cancel();
        }
        self.status = format!("Rendering {} by {}", canvas.width, canvas.height);
        self.open = true;
        self.job = Some(Job::spawn(scene_path, camera, config, canvas));
    }

    /// Picks up a finished render and uploads it as a texture. Call once per
    /// frame, before the egui pass.
    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };

        let Some(outcome) = job.poll() else {
            ctx.request_repaint();
            return;
        };

        let elapsed = job.elapsed().as_secs_f32();
        self.job = None;

        match outcome {
            Outcome::Done(film) => {
                self.texture = Some(ctx.load_texture(
                    "raytraced",
                    color_image(&film),
                    egui::TextureOptions::default(),
                ));
                self.status = format!("Rendered in {elapsed:.2}s");
                self.rendered = Some(film);
            }
            Outcome::Cancelled => self.status = "Cancelled".to_string(),
            Outcome::Failed(why) => self.status = format!("Failed. {why}"),
        }
    }

    /// Draws the window. `scene_path` only names the default save file.
    pub fn ui(&mut self, ctx: &egui::Context, scene_path: &str) {
        if !self.open {
            return;
        }

        let mut open = self.open;
        let mut cancel_clicked = false;
        let mut save_clicked = false;

        egui::Window::new("Raytraced Render")
            .open(&mut open)
            .default_width(560.0)
            .show(ctx, |ui| {
                if let Some(job) = &self.job {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new());
                        ui.label(&self.status);
                    });
                    ui.add(egui::ProgressBar::new(job.progress()).show_percentage());
                    ui.label(format!("{:.1}s elapsed", job.elapsed().as_secs_f32()));
                    cancel_clicked = ui.button("Cancel").clicked();
                } else {
                    ui.label(&self.status);
                }

                if let Some(texture) = &self.texture {
                    save_clicked = ui.button("Save PNG").clicked();
                    ui.separator();
                    ui.add(
                        egui::Image::from_texture(egui::load::SizedTexture::from_handle(texture))
                            .shrink_to_fit(),
                    );
                }
            });

        self.open = open;

        if cancel_clicked && let Some(job) = &self.job {
            job.cancel();
        }
        if save_clicked {
            self.save(scene_path);
        }
    }

    /// Writes the finished image out with the ray tracer's own saver.
    fn save(&mut self, scene_path: &str) {
        if self.rendered.is_none() {
            return;
        }

        let stem = Path::new(scene_path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dialog = rfd::FileDialog::new()
            .add_filter("Image Files", &["png"])
            .set_file_name(format!("{stem}_raytraced"))
            .set_directory(
                std::env::current_dir()
                    .unwrap_or_default()
                    .join("student_outputs")
                    .join("realtime")
                    .join("extra_credit"),
            );

        let Some(path) = dialog.save_file() else {
            return;
        };
        let shown = path.display().to_string();
        if let Some(film) = &self.rendered {
            film.save(&path.to_string_lossy());
        }
        self.status = format!("Saved to \"{shown}\"");
    }
}

/// The film as an egui image
fn color_image(film: &Film) -> egui::ColorImage {
    let bytes: Vec<u8> = film
        .pixels
        .iter()
        .flat_map(|p| [p.r, p.g, p.b, p.a])
        .collect();
    egui::ColorImage::from_rgba_unmultiplied([film.width(), film.height()], &bytes)
}
