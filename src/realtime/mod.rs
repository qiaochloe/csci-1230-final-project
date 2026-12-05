mod instanced;
mod movement;
mod post;
mod targets;
mod uniforms;

use std::collections::HashSet;
use std::num::NonZeroU32;
use std::time::Instant;

use glam::{Mat4, Vec2, Vec3};
use glow::{HasContext, Program};
use winit::keyboard::KeyCode;

use crate::camera::Camera;
use crate::procgen;
use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::mesh::Instance;
use crate::procgen::place::PropParams;
use crate::settings::{PostSettings, Settings};
use crate::utils::shaderloader::ShaderLoader;

use instanced::GpuMesh;
use post::PostPipeline;
pub use post::{BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings};
use targets::SceneTargets;
use uniforms::SceneUniformLocations;

/// Direction the sunlight travels, and the light colors for generated scenes
const SUN_DIR: Vec3 = Vec3::new(0.8, -0.5, -0.35);
const SUN_COLOR: Vec3 = Vec3::new(1.0, 0.95, 0.9);
const AMBIENT_COLOR: Vec3 = Vec3::new(0.1, 0.08, 0.2);

/// How fast the generated asteroid spins about the world up axis, in
/// radians per second
const SPIN_SPEED: f32 = 0.5;

pub struct Realtime {
    /// Time of the last tick, to compute delta time between frames
    last_tick: Instant,

    // Input
    mouse_down: bool,
    prev_mouse_pos: Vec2,
    keys_down: HashSet<KeyCode>,

    /// None until an asteroid is generated
    camera: Option<Camera>,
    near_plane: f32,
    far_plane: f32,

    // GL data
    targets: Option<SceneTargets>, // Offscreen color, normal, and depth
    post: Option<PostPipeline>,
    post_settings: PostSettings,

    // Generated asteroid and props, drawn instanced
    scene_shader: Option<Program>,
    scene_locations: SceneUniformLocations,
    generated: Vec<GpuMesh>,
    spin: bool,
    /// Scene background, black until an asteroid is generated
    background: Vec3,
    /// Current rotation of the generated asteroid about world up
    spin_angle: f32,
}

impl Realtime {
    pub fn new() -> Self {
        Realtime {
            last_tick: Instant::now(),
            mouse_down: false,
            prev_mouse_pos: Vec2::ZERO,
            keys_down: HashSet::new(),
            camera: None,
            near_plane: 0.1,
            far_plane: 100.0,
            targets: None,
            post: None,
            post_settings: PostSettings::default(),
            scene_shader: None,
            scene_locations: SceneUniformLocations::default(),
            generated: Vec::new(),
            spin: true,
            background: Vec3::ZERO,
            spin_angle: 0.0,
        }
    }

    /// Called once at the start of the program. The other OpenGL settings
    /// are set every time in paint_gl because `egui` also changes them
    pub fn init_gl(&mut self, gl: &glow::Context, settings: &Settings) {
        self.last_tick = Instant::now();

        let scene_shader = ShaderLoader::create_shader_program(
            gl,
            "resources/shaders/scene.vert",
            "resources/shaders/scene.frag",
        )
        .unwrap();
        self.scene_shader = Some(scene_shader);
        self.scene_locations = unsafe { SceneUniformLocations::load(gl, scene_shader) };

        // Sized properly on the first paint, once the viewport is known
        self.targets = Some(SceneTargets::new(gl, 1, 1));
        self.post = Some(PostPipeline::new(gl));
        self.settings_changed(settings);
    }

    /// Builds the asteroid and props for `seed` and uploads them
    pub fn generate(
        &mut self,
        gl: &glow::Context,
        seed: u64,
        params: &AsteroidParams,
        props: &PropParams,
    ) {
        self.upload_generated(gl, procgen::generate(seed, params, props));
    }

    /// Uploads an asteroid and props already built on the CPU, so callers
    /// can run the slow procgen step on other threads
    pub fn upload_generated(&mut self, gl: &glow::Context, generated: procgen::Generated) {
        self.destroy_generated(gl);
        self.background = generated.background;

        let mut asteroid = GpuMesh::new(gl, &generated.asteroid);
        asteroid.upload_instances(gl, &[Instance::plain(Mat4::IDENTITY)]);
        self.generated.push(asteroid);

        for (mesh, instances) in &generated.props {
            let mut prop = GpuMesh::new(gl, mesh);
            prop.upload_instances(gl, instances);
            self.generated.push(prop);
        }

        // Keep the user's view when regenerating
        if self.camera.is_none() {
            self.reset_camera();
        }
    }

    /// Puts the camera back at its starting view of the asteroid
    pub fn reset_camera(&mut self) {
        self.camera = Some(Camera::looking_at(
            Vec3::new(0.0, 5.0, 16.0),
            Vec3::ZERO,
            Vec3::Y,
            45f32.to_radians(),
        ));
    }

    fn destroy_generated(&mut self, gl: &glow::Context) {
        for mesh in std::mem::take(&mut self.generated) {
            mesh.destroy(gl);
        }
    }

    /// Draws the generated meshes into the bound scene targets
    fn draw_generated(&self, gl: &glow::Context, view: &Mat4, proj: &Mat4) {
        let loc = &self.scene_locations;
        unsafe {
            gl.use_program(self.scene_shader);
            let model = Mat4::from_rotation_y(self.spin_angle);
            gl.uniform_matrix_4_f32_slice(loc.model_matrix.as_ref(), false, &model.to_cols_array());
            gl.uniform_matrix_4_f32_slice(loc.view_matrix.as_ref(), false, &view.to_cols_array());
            gl.uniform_matrix_4_f32_slice(loc.proj_matrix.as_ref(), false, &proj.to_cols_array());
            gl.uniform_3_f32_slice(loc.sun_dir.as_ref(), &SUN_DIR.normalize().to_array());
            gl.uniform_3_f32_slice(loc.sun_color.as_ref(), &SUN_COLOR.to_array());
            gl.uniform_3_f32_slice(loc.ambient_color.as_ref(), &AMBIENT_COLOR.to_array());
            for mesh in &self.generated {
                mesh.draw(gl);
            }
            gl.use_program(None);
        }
    }

    /// Draws one frame into the currently bound framebuffer and viewport
    pub fn paint_gl(&mut self, gl: &glow::Context) {
        // Where the final image goes
        let mut viewport = [0i32; 4];
        let output_fbo = unsafe {
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
            NonZeroU32::new(gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING) as u32)
                .map(glow::NativeFramebuffer)
        };
        let [_, _, vw, vh] = viewport;

        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);

            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }

        // Nothing to draw until an asteroid is generated
        let Some(camera) = &self.camera else { return };
        let Some(targets) = &mut self.targets else {
            return;
        };

        // Scene pass draws into the offscreen targets
        targets.resize(gl, vw, vh);
        // The background is picked in sRGB like the palette, so convert it to linear
        targets.bind_and_clear(gl, self.background.powf(2.2));

        let view = camera.view_matrix();
        let proj = camera.proj_matrix(1.0 / crate::ASPECT_RATIO, self.near_plane, self.far_plane);
        self.draw_generated(gl, &view, &proj);

        // Post passes read the targets and draw into the output viewport
        if let (Some(targets), Some(post)) = (&self.targets, &mut self.post) {
            post.run(
                gl,
                targets,
                output_fbo,
                viewport,
                &self.post_settings,
                self.near_plane,
                self.far_plane,
            );
        }
    }

    /// Called on program exit
    pub fn finish(&mut self, gl: &glow::Context) {
        self.destroy_generated(gl);
        if let Some(targets) = self.targets.take() {
            targets.destroy(gl);
        }
        if let Some(post) = self.post.take() {
            post.destroy(gl);
        }
    }

    pub fn settings_changed(&mut self, settings: &Settings) {
        self.near_plane = settings.near_plane;
        self.far_plane = settings.far_plane;
        self.post_settings = settings.post;
        self.spin = settings.spin;
    }

    // DO NOT EDIT
    pub fn save_viewport_image(
        &mut self,
        gl: &glow::Context,
        width: i32,
        height: i32,
        file_path: &str,
    ) {
        let fixed_width = width;
        let fixed_height = height;

        unsafe {
            // Create Frame Buffer
            let fbo = gl
                .create_framebuffer()
                .expect("failed to create framebuffer");
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));

            // Create a color attachment texture
            let texture = gl.create_texture().expect("failed to create texture");
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGB as i32,
                fixed_width,
                fixed_height,
                0,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                None,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            );

            // Optional: Create a depth buffer if your rendering uses depth testing
            let rbo = gl
                .create_renderbuffer()
                .expect("failed to create renderbuffer");
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rbo));
            gl.renderbuffer_storage(
                glow::RENDERBUFFER,
                glow::DEPTH_COMPONENT,
                fixed_width,
                fixed_height,
            );
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(rbo),
            );

            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                eprintln!("Error: Framebuffer is not complete!");
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                return;
            }

            // Render to the FBO
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.viewport(0, 0, fixed_width, fixed_height);

            // Clear and render your scene here
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            self.paint_gl(gl);

            // Without this, the default alignment of 4 pads each RGB row whenever
            // width * 3 is not a multiple of 4, shearing the image and overrunning the buffer
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);

            // Read pixels from framebuffer
            let mut pixels = vec![0u8; (fixed_width * fixed_height * 3) as usize];
            gl.read_pixels(
                0,
                0,
                fixed_width,
                fixed_height,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(&mut pixels),
            );

            // Unbind the framebuffer to return to default rendering to the screen
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);

            // Convert to an image and flip it vertically
            let image = image::RgbImage::from_raw(fixed_width as u32, fixed_height as u32, pixels)
                .expect("pixel buffer had the wrong size");
            let flipped_image = image::imageops::flip_vertical(&image);

            // Save to file
            if flipped_image.save(file_path).is_err() {
                eprintln!("Failed to save image to {}", file_path);
            }

            // Clean up
            gl.delete_texture(texture);
            gl.delete_renderbuffer(rbo);
            gl.delete_framebuffer(fbo);
        }
    }
}
