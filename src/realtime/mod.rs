mod input;
mod instanced;
mod post;
mod shadow;
mod sky;
mod targets;
mod uniforms;

use std::collections::HashSet;
use std::num::NonZeroU32;
use std::time::Instant;

use glam::{Mat4, Vec2, Vec3};
use glow::{HasContext, Program};
use winit::keyboard::KeyCode;

use crate::camera::{Camera, CameraMode};
use crate::procgen;
use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::mesh::Instance;
use crate::procgen::place::PropParams;
use crate::settings::{
    PostSettings, Settings, ShadowSettings, SunSettings, ToonSettings, ViewMode,
};
use crate::utils::shaderloader::ShaderLoader;

use instanced::GpuMesh;
use post::PostPipeline;
pub use post::{BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings};
use shadow::ShadowMap;
use sky::Sky;
use targets::SceneTargets;
use uniforms::{SceneUniformLocations, ShadowUniformLocations};

/// Light color for generated scenes. The direction comes from the sun
/// settings, and the shadow band color from the asteroid's seed
const SUN_COLOR: Vec3 = Vec3::new(1.0, 0.95, 0.9);
/// Shadow band color before an asteroid is generated, in sRGB like the
/// palette
const DEFAULT_SHADE: Vec3 = Vec3::new(0.25, 0.2, 0.35);

/// Neon accent for the toon rim light, and how tight the rim is
const RIM_COLOR: Vec3 = Vec3::new(0.35, 1.2, 1.6);
const RIM_POWER: f32 = 3.0;

/// Starting orbit view of a generated asteroid, the same view as a camera
/// at (0, 5, 16) looking at the origin
const START_DISTANCE: f32 = 16.76;
const START_PITCH_DEGREES: f32 = 17.35;
const FIELD_OF_VIEW_DEGREES: f32 = 45.0;
/// Farthest the orbit camera may zoom out
const MAX_ORBIT_DISTANCE: f32 = 60.0;

/// Where the sun disc sits in the sky, in degrees like `SunSettings`. This
/// is decoration, apart from the light. A sun in the starting view would
/// have to be behind the asteroid and light it from the back, so the disc
/// sits in the upper left of that view while the light stays in front
const SUN_DISC_AZIMUTH: f32 = 204.0;
const SUN_DISC_ELEVATION: f32 = 0.0;

/// How fast the generated asteroid spins about the world up axis, in
/// radians per second
const SPIN_SPEED: f32 = 0.5;

pub struct Realtime {
    /// Time of the last tick, to compute delta time between frames
    last_tick: Instant,

    // Input
    /// Left button turns the camera
    mouse_down: bool,
    /// Right button moves the sun
    sun_drag: bool,
    prev_mouse_pos: Vec2,
    keys_down: HashSet<KeyCode>,
    /// Where the scene is drawn in the window, as x, y from the top, width,
    /// and height in physical pixels. The arcball is centered on it
    view_rect: [f32; 4],

    /// None until an asteroid is generated
    camera: Option<Camera>,
    camera_mode: CameraMode,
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
    /// Shadow band color of the generated asteroid, in sRGB
    shade_color: Vec3,
    /// Current rotation of the generated asteroid about world up
    spin_angle: f32,
    /// Radius around the origin of the bare asteroid, which the orbit
    /// camera may not enter
    asteroid_radius: f32,
    /// Radius around the origin that holds the asteroid and every prop,
    /// which the light frustum covers
    scene_radius: f32,

    // Sun, shadows, and sky
    sun: SunSettings,
    shadow_settings: ShadowSettings,
    toon: ToonSettings,
    shadow_shader: Option<Program>,
    shadow_locations: ShadowUniformLocations,
    shadow_map: Option<ShadowMap>,
    sky: Option<Sky>,
}

impl Realtime {
    pub fn new() -> Self {
        Realtime {
            last_tick: Instant::now(),
            mouse_down: false,
            sun_drag: false,
            prev_mouse_pos: Vec2::ZERO,
            keys_down: HashSet::new(),
            view_rect: [0.0, 0.0, 1.0, 1.0],
            camera: None,
            camera_mode: CameraMode::default(),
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
            shade_color: DEFAULT_SHADE,
            spin_angle: 0.0,
            asteroid_radius: 1.0,
            scene_radius: 1.0,
            sun: SunSettings::default(),
            shadow_settings: ShadowSettings::default(),
            toon: ToonSettings::default(),
            shadow_shader: None,
            shadow_locations: ShadowUniformLocations::default(),
            shadow_map: None,
            sky: None,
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

        let shadow_shader = ShaderLoader::create_shader_program(
            gl,
            "resources/shaders/shadow.vert",
            "resources/shaders/shadow.frag",
        )
        .unwrap();
        self.shadow_shader = Some(shadow_shader);
        self.shadow_locations = unsafe { ShadowUniformLocations::load(gl, shadow_shader) };

        // Sized properly on the first paint, once the viewport is known
        self.targets = Some(SceneTargets::new(gl, 1, 1));
        self.post = Some(PostPipeline::new(gl));
        self.shadow_map = Some(ShadowMap::new(gl, settings.shadow.map_size));
        self.sky = Some(Sky::new(gl));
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
        self.shade_color = generated.shade;
        (self.asteroid_radius, self.scene_radius) = generated.bounding_radii();

        let mut asteroid = GpuMesh::new(gl, &generated.asteroid);
        asteroid.upload_instances(gl, &[Instance::plain(Mat4::IDENTITY)]);
        self.generated.push(asteroid);

        for (mesh, instances) in &generated.props {
            let mut prop = GpuMesh::new(gl, mesh);
            prop.upload_instances(gl, instances);
            self.generated.push(prop);
        }

        // Keep the user's view when regenerating, but outside the new
        // asteroid, which may be bigger
        let min_distance = self.min_orbit_distance();
        match &mut self.camera {
            None => self.reset_camera(),
            Some(camera) => camera.set_orbit_limits(min_distance, MAX_ORBIT_DISTANCE),
        }
    }

    /// Closest the orbit camera may get to the center of the asteroid
    fn min_orbit_distance(&self) -> f32 {
        self.asteroid_radius * 1.1
    }

    /// Puts the camera back at its starting view of the asteroid, in the
    /// current camera mode
    pub fn reset_camera(&mut self) {
        let mut camera = Camera::orbit(
            Vec3::ZERO,
            START_DISTANCE,
            0.0,
            START_PITCH_DEGREES.to_radians(),
            FIELD_OF_VIEW_DEGREES.to_radians(),
        );
        camera.set_orbit_limits(self.min_orbit_distance(), MAX_ORBIT_DISTANCE);
        camera.set_mode(self.camera_mode);
        self.camera = Some(camera);
    }

    fn destroy_generated(&mut self, gl: &glow::Context) {
        for mesh in std::mem::take(&mut self.generated) {
            mesh.destroy(gl);
        }
    }

    /// The spin of the generated asteroid, applied after every instance
    fn spin_matrix(&self) -> Mat4 {
        Mat4::from_rotation_y(self.spin_angle)
    }

    /// Fits the light frustum to the scene and renders the generated meshes'
    /// depth from the sun
    fn render_shadow_pass(&mut self, gl: &glow::Context) {
        // Centered on the spin axis, so it covers the asteroid at any spin
        let (direction, radius) = (self.sun.direction(), self.scene_radius);
        let spin = self.spin_matrix();
        let Some(shadow_map) = &mut self.shadow_map else {
            return;
        };
        shadow_map.set_resolution(gl, self.shadow_settings.map_size);
        shadow_map.update_light(direction, Vec3::ZERO, radius);

        let loc = &self.shadow_locations;
        shadow_map.begin(gl, self.shadow_settings.cull_front);
        unsafe {
            gl.use_program(self.shadow_shader);
            gl.uniform_matrix_4_f32_slice(loc.model_matrix.as_ref(), false, &spin.to_cols_array());
            gl.uniform_matrix_4_f32_slice(
                loc.light_space.as_ref(),
                false,
                &shadow_map.light_space().to_cols_array(),
            );
            for mesh in &self.generated {
                mesh.draw(gl);
            }
            gl.use_program(None);
        }
        shadow_map.end(gl);
    }

    /// Draws the generated meshes into the bound scene targets with toon
    /// shading and the shadow map
    fn draw_generated(&self, gl: &glow::Context, view: &Mat4, proj: &Mat4, camera_pos: Vec3) {
        let Some(shadow_map) = &self.shadow_map else {
            return;
        };
        let loc = &self.scene_locations;
        let shadow = &self.shadow_settings;
        let toon = &self.toon;
        unsafe {
            gl.use_program(self.scene_shader);
            let matrix = |location: &Option<glow::UniformLocation>, m: Mat4| {
                gl.uniform_matrix_4_f32_slice(location.as_ref(), false, &m.to_cols_array());
            };
            matrix(&loc.model_matrix, self.spin_matrix());
            matrix(&loc.view_matrix, *view);
            matrix(&loc.proj_matrix, *proj);
            matrix(&loc.light_space, shadow_map.light_space());
            gl.uniform_3_f32_slice(loc.camera_pos.as_ref(), &camera_pos.to_array());

            gl.uniform_3_f32_slice(loc.sun_dir.as_ref(), &self.sun.direction().to_array());
            gl.uniform_3_f32_slice(loc.sun_color.as_ref(), &SUN_COLOR.to_array());
            // The shade is picked in sRGB like the palette, so convert it to linear
            gl.uniform_3_f32_slice(
                loc.shade_color.as_ref(),
                &self.shade_color.powf(2.2).to_array(),
            );

            // With toon shading off, 0 bands tells the shader to skip
            // banding and the rim light and glow are dropped
            let on = toon.enabled;
            let bands = if on { toon.bands.max(1) } else { 0 };
            let rim = if on { toon.rim_strength } else { 0.0 };
            let emissive = if on { toon.emissive_strength } else { 0.0 };
            gl.uniform_1_i32(loc.toon_bands.as_ref(), bands);
            gl.uniform_1_f32(loc.toon_threshold.as_ref(), toon.threshold);
            gl.uniform_3_f32_slice(loc.rim_color.as_ref(), &RIM_COLOR.to_array());
            gl.uniform_1_f32(loc.rim_power.as_ref(), RIM_POWER);
            gl.uniform_1_f32(loc.rim_strength.as_ref(), rim);
            gl.uniform_1_f32(loc.emissive_strength.as_ref(), emissive);

            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(shadow_map.depth()));
            gl.uniform_1_i32(loc.shadow_map.as_ref(), 0);
            gl.uniform_1_i32(loc.shadows_enabled.as_ref(), shadow.enabled as i32);
            gl.uniform_1_i32(
                loc.pcf_radius.as_ref(),
                shadow.pcf_radius.clamp(0, ShadowSettings::MAX_PCF_RADIUS),
            );
            gl.uniform_1_f32(loc.shadow_bias_min.as_ref(), shadow.bias_min);
            gl.uniform_1_f32(loc.shadow_bias_slope.as_ref(), shadow.bias_slope);

            for mesh in &self.generated {
                mesh.draw(gl);
            }

            gl.bind_texture(glow::TEXTURE_2D, None);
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
            gl.cull_face(glow::BACK);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);

            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }

        // Nothing to draw until an asteroid is generated
        let Some(camera) = &self.camera else { return };
        let view = camera.view_matrix();
        let proj = camera.proj_matrix(vw as f32 / vh.max(1) as f32, self.near_plane, self.far_plane);
        let camera_pos = camera.pos();

        // 1. Depth from the sun. Skipped when shadows are off, unless the
        // debug view shows the map
        let shadow_view = self.post_settings.view_mode == ViewMode::ShadowMap;
        if self.shadow_settings.enabled || shadow_view {
            self.render_shadow_pass(gl);
        }

        // 2. Scene pass draws into the offscreen targets
        let Some(targets) = &mut self.targets else {
            return;
        };
        targets.resize(gl, vw, vh);
        // The background is picked in sRGB like the palette, so convert it to linear
        let background = self.background.powf(2.2);
        targets.bind_and_clear(gl, background);

        // Sky first. It writes no depth, so everything covers it
        if let Some(sky) = &self.sky {
            let sun_disc = SunSettings {
                azimuth: SUN_DISC_AZIMUTH,
                elevation: SUN_DISC_ELEVATION,
                show: true,
            };
            sky.draw(
                gl,
                proj * view,
                camera_pos,
                sun_disc.to_sun(),
                background,
                self.sun.show,
            );
        }
        self.draw_generated(gl, &view, &proj, camera_pos);

        // 3. Post passes read the targets and draw into the output viewport
        let shadow_texture = self.shadow_map.as_ref().map(ShadowMap::depth);
        if let (Some(targets), Some(post)) = (&self.targets, &mut self.post) {
            post.run(
                gl,
                targets,
                shadow_texture,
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
        if let Some(shadow_map) = self.shadow_map.take() {
            shadow_map.destroy(gl);
        }
        if let Some(sky) = self.sky.take() {
            sky.destroy(gl);
        }
        unsafe {
            for program in [self.scene_shader.take(), self.shadow_shader.take()]
                .into_iter()
                .flatten()
            {
                gl.delete_program(program);
            }
        }
    }

    pub fn settings_changed(&mut self, settings: &Settings) {
        self.near_plane = settings.near_plane;
        self.far_plane = settings.far_plane;
        self.post_settings = settings.post;
        self.spin = settings.spin;
        self.sun = settings.sun;
        self.toon = settings.toon;
        // The shadow map is resized on the next paint, which has the GL context
        self.shadow_settings = settings.shadow;

        self.camera_mode = settings.camera_mode;
        if let Some(camera) = &mut self.camera {
            camera.set_mode(settings.camera_mode);
        }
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
