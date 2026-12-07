mod input;
mod instanced;
mod lights;
mod post;
mod shadow;
mod shape;
mod sky;
mod targets;
mod uniforms;

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::time::Instant;

use glam::{Mat3, Mat4, Vec2, Vec3};
use glow::{HasContext, Program};
use winit::keyboard::KeyCode;

use crate::camera::{Camera, CameraMode};
use crate::geometry::{
    Builder, cone::ConeBuilder, cube::CubeBuilder, cylinder::CylinderBuilder, mesh::Mesh,
    sphere::SphereBuilder,
};
use crate::procgen;
use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::mesh::Instance;
use crate::procgen::place::PropParams;
use crate::settings::{
    PostSettings, Settings, ShadowSettings, SunSettings, ToonSettings, ViewMode,
};
use crate::utils::{
    scenedata::PrimitiveType,
    sceneparser::{RenderData, SceneParser},
    shaderloader::ShaderLoader,
};

use instanced::GpuMesh;
use lights::LightUniforms;
use post::PostPipeline;
pub use post::{BloomSettings, GradeSettings, OutlineSettings, TonemapSettings};
use shadow::ShadowMap;
use shape::Shape;
use sky::Sky;
use targets::SceneTargets;
use uniforms::{SceneUniformLocations, ShadowUniformLocations, UniformLocations};

/// Light colors for generated scenes. The shadow band color comes from the
/// asteroid's seed instead
const SUN_COLOR: Vec3 = Vec3::new(1.0, 0.95, 0.9);
/// Shadow band color before an asteroid is generated
const DEFAULT_SHADE: Vec3 = Vec3::new(0.25, 0.2, 0.35);

/// Neon accent for the toon rim light, and how tight the rim is
const RIM_COLOR: Vec3 = Vec3::new(0.35, 1.2, 1.6);
const RIM_POWER: f32 = 3.0;

/// How fast the generated asteroid spins about the world up axis, in
/// radians per second
const SPIN_SPEED: f32 = 0.5;

/// Starting orbit view of a generated asteroid, the same view as the old
/// fixed camera at (0, 5, 16) looking at the origin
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

pub struct Realtime {
    // Tick variables
    last_tick: Instant, // Stores time of the last tick, to compute delta time between frames

    // Input variables
    mouse_down: bool,                // Left button rotates the camera
    sun_drag: bool,                  // Right button moves the sun
    prev_mouse_pos: Vec2,            // Stores mouse position
    key_map: HashMap<KeyCode, bool>, // Stores whether keys are pressed or not
    /// Where the scene is drawn in the window, as x, y from the top, width,
    /// and height in physical pixels. The arcball is centered on it
    view_rect: [f32; 4],

    // Device correction variables
    device_pixel_ratio: f64,

    // Scene data
    render_data: RenderData,
    camera: Option<Camera>, // None until a scene file or asteroid provides one
    camera_mode: CameraMode,
    near_plane: f32,
    far_plane: f32,
    param1: i32,
    param2: i32,

    // GL data
    shader: Option<Program>,
    locations: UniformLocations,
    shapes: Vec<Shape>, // One per primitive type, ordered by `shape_for`
    meshes: HashMap<String, Shape>, // One per .obj file in the loaded scene
    targets: Option<SceneTargets>, // Offscreen color, normal, and depth
    post: Option<PostPipeline>,
    post_settings: PostSettings,

    // Generated asteroid and props, drawn instanced with toon shading
    scene_shader: Option<Program>,
    scene_locations: SceneUniformLocations,
    generated: Vec<GpuMesh>,
    spin: bool,
    /// Scene background, black until an asteroid is generated
    background: Vec3,
    /// Shadow band color of the generated asteroid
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
        let mut key_map = HashMap::new();
        key_map.insert(KeyCode::KeyW, false);
        key_map.insert(KeyCode::KeyA, false);
        key_map.insert(KeyCode::KeyS, false);
        key_map.insert(KeyCode::KeyD, false);
        key_map.insert(KeyCode::ControlLeft, false);
        key_map.insert(KeyCode::ControlRight, false);
        key_map.insert(KeyCode::Space, false);

        Realtime {
            last_tick: Instant::now(),
            mouse_down: false,
            sun_drag: false,
            prev_mouse_pos: Vec2::new(0.0, 0.0),
            key_map,
            view_rect: [0.0, 0.0, 1.0, 1.0],
            device_pixel_ratio: 1.0,
            render_data: RenderData::default(),
            camera: None,
            camera_mode: CameraMode::default(),

            near_plane: 0.1,
            far_plane: 100.0,
            param1: 1,
            param2: 1,
            shader: None,
            locations: UniformLocations::default(),
            shapes: Vec::new(),
            meshes: HashMap::new(),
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

    // Called once at the start of the program
    pub fn init_gl(
        &mut self,
        gl: &glow::Context,
        width: i32,
        height: i32,
        device_pixel_ratio: f64,
    ) {
        self.device_pixel_ratio = device_pixel_ratio;
        self.last_tick = Instant::now();

        unsafe {
            // Tell OpenGL how big the screen is
            gl.viewport(
                0,
                0,
                (width as f64 * self.device_pixel_ratio) as i32,
                (height as f64 * self.device_pixel_ratio) as i32,
            );
            // The other OpenGL settings are set every time in paint_gl
            // because `egui` also modifies them on every frame
        }

        // Create and bind the shader program
        let shader = ShaderLoader::create_shader_program(
            gl,
            "resources/shaders/default.vert",
            "resources/shaders/default.frag",
        )
        .unwrap();
        self.shader = Some(shader);

        // Load uniforms and get their locations
        self.locations = unsafe { UniformLocations::load(gl, shader) };
        // Build shape data
        self.build_shapes(gl, self.param1, self.param2);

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
        self.shadow_map = Some(ShadowMap::new(gl, self.shadow_settings.map_size));
        self.sky = Some(Sky::new(gl));
    }

    /// The Shape a primitive draws with. The four tessellated primitives come
    /// from `shapes`, and meshes from the per-file cache
    fn shape_for(&self, primitive_type: &PrimitiveType) -> Option<&Shape> {
        match primitive_type {
            PrimitiveType::Cube => self.shapes.first(),
            PrimitiveType::Cone => self.shapes.get(1),
            PrimitiveType::Cylinder => self.shapes.get(2),
            PrimitiveType::Sphere => self.shapes.get(3),
            PrimitiveType::Mesh(path) => self.meshes.get(path),
        }
    }

    // Builds the four primitive Shapes from scratch. Called once in
    // init_gl and whenever the tessellation parameters change.
    fn build_shapes(&mut self, gl: &glow::Context, param1: i32, param2: i32) {
        self.destroy_shapes(gl);
        self.shapes = vec![
            Shape::new(gl, &CubeBuilder::new(param1, param2).build()),
            Shape::new(gl, &ConeBuilder::new(param1, param2).build()),
            Shape::new(gl, &CylinderBuilder::new(param1, param2).build()),
            Shape::new(gl, &SphereBuilder::new(param1, param2).build()),
        ];
    }

    fn destroy_shapes(&mut self, gl: &glow::Context) {
        for shape in std::mem::take(&mut self.shapes) {
            shape.destroy(gl);
        }
    }

    // Uploads one Shape per distinct .obj file in the loaded scene. Meshes
    // ignore the tessellation parameters, so they are built once per scene
    fn build_meshes(&mut self, gl: &glow::Context) {
        self.destroy_meshes(gl);
        for render_shape in &self.render_data.shapes {
            let PrimitiveType::Mesh(path) = &render_shape.primitive.primitive_type else {
                continue;
            };
            if self.meshes.contains_key(path) {
                continue;
            }
            self.meshes
                .insert(path.clone(), Shape::new(gl, &Mesh::load(path).data));
        }
    }

    fn destroy_meshes(&mut self, gl: &glow::Context) {
        for (_, shape) in std::mem::take(&mut self.meshes) {
            shape.destroy(gl);
        }
    }

    /// Builds the asteroid and props for `seed` and uploads them
    pub fn generate(
        &mut self,
        gl: &glow::Context,
        seed: u64,
        params: &AsteroidParams,
        props: &PropParams,
    ) {
        self.destroy_generated(gl);
        let generated = procgen::generate(seed, params, props);
        self.background = generated.background;
        self.shade_color = generated.shape.shade_color();
        (self.asteroid_radius, self.scene_radius) = generated.bounding_radii();

        let mut asteroid = GpuMesh::new(gl, &generated.asteroid);
        asteroid.upload_instances(gl, &[Instance::plain(Mat4::IDENTITY)]);
        self.generated.push(asteroid);

        for (mesh, instances) in &generated.props {
            let mut prop = GpuMesh::new(gl, mesh);
            prop.upload_instances(gl, instances);
            self.generated.push(prop);
        }

        let min_distance = self.min_orbit_distance();
        match &mut self.camera {
            // Without a scene file there is no camera yet
            None => self.reset_camera(),
            // A new asteroid may be bigger, so keep the camera outside it
            Some(camera) => camera.set_orbit_limits(min_distance, MAX_ORBIT_DISTANCE),
        }
    }

    /// Closest the orbit camera may get to the center of the asteroid
    fn min_orbit_distance(&self) -> f32 {
        self.asteroid_radius * 1.1
    }

    /// Puts the camera back at its starting view, in the current camera
    /// mode. That is the view of the asteroid once one is generated, and the
    /// scene file camera otherwise
    pub fn reset_camera(&mut self) {
        let mut camera = if !self.generated.is_empty() {
            let mut camera = Camera::orbit(
                Vec3::ZERO,
                START_DISTANCE,
                0.0,
                START_PITCH_DEGREES.to_radians(),
                FIELD_OF_VIEW_DEGREES.to_radians(),
            );
            camera.set_orbit_limits(self.min_orbit_distance(), MAX_ORBIT_DISTANCE);
            camera
        } else if !self.render_data.shapes.is_empty() {
            Camera::new(&self.render_data.camera_data)
        } else {
            self.camera = None;
            return;
        };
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
            gl.uniform_3_f32_slice(loc.shade_color.as_ref(), &self.shade_color.to_array());

            gl.uniform_1_i32(loc.toon_bands.as_ref(), toon.bands.max(1));
            gl.uniform_1_f32(loc.toon_threshold.as_ref(), toon.threshold);
            gl.uniform_3_f32_slice(loc.rim_color.as_ref(), &RIM_COLOR.to_array());
            gl.uniform_1_f32(loc.rim_power.as_ref(), RIM_POWER);
            gl.uniform_1_f32(loc.rim_strength.as_ref(), toon.rim_strength);
            gl.uniform_1_f32(loc.emissive_strength.as_ref(), toon.emissive_strength);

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

    // Called whenever the OpenGL context changes or by an update() request
    pub fn paint_gl(&mut self, gl: &glow::Context) {
        // Where the final image goes
        let mut viewport = [0i32; 4];
        let output_fbo = unsafe {
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
            NonZeroU32::new(gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING) as u32)
                .map(glow::NativeFramebuffer)
        };
        let [_, _, vw, vh] = viewport;

        // Set OpenGL settings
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

        // Nothing to draw until a scene file or asteroid gives a camera
        let Some(camera) = &self.camera else { return };
        let aspect = 1.0 / crate::ASPECT_RATIO;
        let view = camera.view_matrix();
        let proj = camera.proj_matrix(aspect, self.near_plane, self.far_plane);
        let camera_pos = camera.pos();

        // 1. Depth from the sun. Skipped when shadows are off, unless the
        // debug view shows the map
        let has_generated = !self.generated.is_empty();
        let shadow_view = self.post_settings.view_mode == ViewMode::ShadowMap;
        if has_generated && (self.shadow_settings.enabled || shadow_view) {
            self.render_shadow_pass(gl);
        }

        // 2. Scene pass draws into the offscreen targets
        let Some(targets) = &mut self.targets else {
            return;
        };
        targets.resize(gl, vw, vh);
        targets.bind_and_clear(gl, self.background);

        // Sky first. It writes no depth, so everything covers it
        if has_generated && let Some(sky) = &self.sky {
            sky.draw(
                gl,
                proj * view,
                camera_pos,
                SunSettings {
                    azimuth: SUN_DISC_AZIMUTH,
                    elevation: SUN_DISC_ELEVATION,
                    show: true,
                }
                .to_sun(),
                self.background,
                self.sun.show,
            );
        }

        unsafe {
            // Use the shader program
            gl.use_program(self.shader);

            // Set the view and projection matrices
            gl.uniform_matrix_4_f32_slice(
                self.locations.view_matrix.as_ref(),
                false,
                &view.to_cols_array(),
            );
            gl.uniform_matrix_4_f32_slice(
                self.locations.proj_matrix.as_ref(),
                false,
                &proj.to_cols_array(),
            );

            // Set the other constants in global data
            gl.uniform_1_f32(self.locations.ka.as_ref(), self.render_data.global_data.ka);
            gl.uniform_1_f32(self.locations.kd.as_ref(), self.render_data.global_data.kd);
            gl.uniform_1_f32(self.locations.ks.as_ref(), self.render_data.global_data.ks);

            // Set lights
            let light_uniforms = LightUniforms::pack(&self.render_data.lights);
            light_uniforms.upload(gl, &self.locations);

            // Set the camera position
            gl.uniform_3_f32(
                self.locations.camera_pos.as_ref(),
                camera_pos.x,
                camera_pos.y,
                camera_pos.z,
            );

            // Iterate through the shapes
            for render_shape in &self.render_data.shapes {
                // Set the CTM
                gl.uniform_matrix_4_f32_slice(
                    self.locations.model_matrix.as_ref(),
                    false,
                    &render_shape.ctm.to_cols_array(),
                );

                // Normals transform by the inverse transpose
                let normal_matrix = Mat3::from_mat4(render_shape.ctm).inverse().transpose();
                gl.uniform_matrix_3_f32_slice(
                    self.locations.normal_matrix.as_ref(),
                    false,
                    &normal_matrix.to_cols_array(),
                );

                // Set shininess and material information
                gl.uniform_1_f32(
                    self.locations.shininess.as_ref(),
                    render_shape.primitive.material.shininess,
                );

                let material = &render_shape.primitive.material;
                gl.uniform_4_f32_slice(
                    self.locations.c_ambient.as_ref(),
                    &material.c_ambient.to_array(),
                );
                gl.uniform_4_f32_slice(
                    self.locations.c_diffuse.as_ref(),
                    &material.c_diffuse.to_array(),
                );
                gl.uniform_4_f32_slice(
                    self.locations.c_specular.as_ref(),
                    &material.c_specular.to_array(),
                );
                gl.uniform_4_f32_slice(
                    self.locations.c_emissive.as_ref(),
                    &material.c_emissive.to_array(),
                );

                // Get the shape and draw it
                if let Some(shape) = self.shape_for(&render_shape.primitive.primitive_type) {
                    shape.draw(gl);
                }
            }

            // Unbind program
            gl.use_program(None);
        }

        if has_generated {
            self.draw_generated(gl, &view, &proj, camera_pos);
        }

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

    // Called when window size changes
    pub fn resize_gl(&mut self, gl: &glow::Context, width: i32, height: i32) {
        // Tells OpenGL how big the screen is
        unsafe {
            gl.viewport(
                0,
                0,
                (width as f64 * self.device_pixel_ratio) as i32,
                (height as f64 * self.device_pixel_ratio) as i32,
            );
        }
    }

    // Called on program exit
    pub fn finish(&mut self, gl: &glow::Context) {
        self.destroy_shapes(gl);
        self.destroy_meshes(gl);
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
            for program in [
                self.shader.take(),
                self.scene_shader.take(),
                self.shadow_shader.take(),
            ]
            .into_iter()
            .flatten()
            {
                gl.delete_program(program);
            }
        }
    }

    pub fn scene_changed(&mut self, gl: &glow::Context, scene_file_path: &str) {
        let mut render_data = RenderData::default();
        if SceneParser::parse(scene_file_path, &mut render_data) {
            // Loading a scene resets the camera to the one in the file
            let mut camera = Camera::new(&render_data.camera_data);
            camera.set_mode(self.camera_mode);
            self.camera = Some(camera);
            self.render_data = render_data;
            self.build_meshes(gl);
        } else {
            eprintln!("Error loading scene: \"{}\".", scene_file_path);
        }
    }

    pub fn settings_changed(&mut self, gl: &glow::Context, settings: &Settings) {
        self.near_plane = settings.near_plane;
        self.far_plane = settings.far_plane;
        self.post_settings = settings.post;
        self.spin = settings.spin;
        self.sun = settings.sun;
        self.toon = settings.toon;
        self.shadow_settings = settings.shadow;
        if let Some(shadow_map) = &mut self.shadow_map {
            shadow_map.set_resolution(gl, settings.shadow.map_size);
        }

        self.camera_mode = settings.camera_mode;
        if let Some(camera) = &mut self.camera {
            camera.set_mode(settings.camera_mode);
        }

        // If the params changed, rebuild the shapes
        if settings.shape_parameter1 != self.param1 || settings.shape_parameter2 != self.param2 {
            self.param1 = settings.shape_parameter1;
            self.param2 = settings.shape_parameter2;
            self.build_shapes(gl, self.param1, self.param2);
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
