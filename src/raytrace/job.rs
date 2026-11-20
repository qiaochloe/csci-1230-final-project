use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use ray::config::{Canvas, Config};
use ray::film::Film;
use ray::render::raytracescene::RayTraceScene;
use ray::render::sampling::SuperSampler;
use ray::render::shading::Shader;
use ray::rgba::RGBA;
use ray::scene::data::SceneCameraData;
use ray::scene::parser::{RenderData, SceneParser};
use rayon::prelude::*;

/// How a render ended
pub enum Outcome {
    Done(Film),
    Cancelled,
    Failed(String),
}

/// A render running on a background thread, so the viewport stays live while
/// the ray tracer works
pub struct Job {
    rx: Receiver<Outcome>,
    /// Pixels finished so far
    progress: Arc<AtomicUsize>,
    cancel: Arc<AtomicBool>,
    total: usize,
    started: Instant,
}

impl Job {
    pub fn spawn(
        scene_path: String,
        camera: SceneCameraData,
        config: Config,
        canvas: Canvas,
    ) -> Self {
        let (tx, rx) = channel();
        let progress = Arc::new(AtomicUsize::new(0));
        let cancel = Arc::new(AtomicBool::new(false));

        let worker_progress = Arc::clone(&progress);
        let worker_cancel = Arc::clone(&cancel);
        std::thread::spawn(move || {
            let outcome = Self::render(
                &scene_path,
                camera,
                &config,
                canvas,
                &worker_progress,
                &worker_cancel,
            );
            // The receiver is gone if the window closed or another render
            // replaced this one
            let _ = tx.send(outcome);
        });

        Job {
            rx,
            progress,
            cancel,
            total: canvas.pixel_count(),
            started: Instant::now(),
        }
    }

    /// How far along the render is, from 0 to 1
    pub fn progress(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        self.progress.load(Ordering::Relaxed) as f32 / self.total as f32
    }

    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// The outcome once the worker has one, or `None` while it is still going
    pub fn poll(&self) -> Option<Outcome> {
        match self.rx.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Outcome::Failed("the render thread stopped".to_string()))
            }
        }
    }

    /// Parses the scene, swaps in the live camera, and traces every pixel
    /// This needs to be written again to support partial progress and cancellation
    fn render(
        scene_path: &str,
        camera: SceneCameraData,
        config: &Config,
        canvas: Canvas,
        progress: &AtomicUsize,
        cancel: &AtomicBool,
    ) -> Outcome {
        // The ray tracer reads the scene with its own parser
        let mut data = RenderData::default();
        if !SceneParser::parse(scene_path, &mut data) {
            return Outcome::Failed(format!("could not parse \"{scene_path}\""));
        }

        // The viewport provides the state of the camera
        data.camera_data = camera;

        // Building the scene loads every texture image and builds the BVH
        let scene = RayTraceScene::new(data, config, canvas);
        let shader = Shader::new(config, &scene);
        let sampler = SuperSampler::new(config);

        let mut film = Film::new(canvas);
        let width = film.width();

        film.pixels
            .par_iter_mut()
            .enumerate()
            .for_each(|(index, pixel)| {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }

                // The color of the primary ray through the continuous view-plane
                // position (i, j), or `None` where it hits nothing
                let trace = |i: f32, j: f32, footprint: f32| {
                    let ray =
                        scene
                            .camera
                            .primary_ray(i, j, footprint, config.enable_ray_differentials);
                    shader.trace(&ray, 0)
                };

                if let Some(color) = sampler.sample(index % width, index / width, &trace) {
                    *pixel = RGBA::to_rgba(color);
                }
                progress.fetch_add(1, Ordering::Relaxed);
            });

        if cancel.load(Ordering::Relaxed) {
            Outcome::Cancelled
        } else {
            Outcome::Done(film)
        }
    }
}
