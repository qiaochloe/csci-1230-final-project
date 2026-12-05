mod instanced;
mod lights;
mod movement;
mod post;
mod shape;
mod targets;
mod uniforms;

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::time::Instant;

use glam::{Mat3, Mat4, Vec2, Vec3};
use glow::{HasContext, Program};
use winit::keyboard::KeyCode;

use crate::camera::Camera;
use crate::geometry::{
    Builder, cone::ConeBuilder, cube::CubeBuilder, cylinder::CylinderBuilder, mesh::Mesh,
    sphere::SphereBuilder,
};
use crate::procgen;
use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::mesh::Instance;
use crate::procgen::place::PropParams;
use crate::settings::{PostSettings, Settings};
use crate::utils::{
    scenedata::PrimitiveType,
    sceneparser::{RenderData, SceneParser},
    shaderloader::ShaderLoader,
};

use instanced::GpuMesh;
use lights::LightUniforms;
use post::PostPipeline;
pub use post::{BloomSettings, GradeSettings, OutlineSettings, StarSettings, TonemapSettings};
use shape::Shape;
use targets::SceneTargets;
use uniforms::{SceneUniformLocations, UniformLocations};

/// Direction the sunlight travels, and the light colors for generated scenes
const SUN_DIR: Vec3 = Vec3::new(0.8, -0.5, -0.35);
const SUN_COLOR: Vec3 = Vec3::new(1.0, 0.95, 0.9);
const AMBIENT_COLOR: Vec3 = Vec3::new(0.1, 0.08, 0.2);

/// How fast the generated asteroid spins about the world up axis, in
/// radians per second
const SPIN_SPEED: f32 = 0.5;

pub struct Realtime {
    // Tick variables
    last_tick: Instant, // Stores time of the last tick, to compute delta time between frames

    // Input variables
    mouse_down: bool,                // Stores state of left mouse button
    prev_mouse_pos: Vec2,            // Stores mouse position
    key_map: HashMap<KeyCode, bool>, // Stores whether keys are pressed or not

    // Device correction variables
    device_pixel_ratio: f64,

    // Scene data
    render_data: RenderData,
    camera: Option<Camera>, // None until a scene file provides camera data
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
            prev_mouse_pos: Vec2::new(0.0, 0.0),
            key_map,
            device_pixel_ratio: 1.0,
            render_data: RenderData::default(),
            camera: None,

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
            spin_angle: 0.0,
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

        // Sized properly on the first paint, once the viewport is known
        self.targets = Some(SceneTargets::new(gl, 1, 1));
        self.post = Some(PostPipeline::new(gl));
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

        // Without a scene file there is no camera yet
        if self.camera.is_none() {
            self.reset_camera();
        }
    }

    /// Puts the camera back at its starting view. That is the view of the
    /// asteroid once one is generated, and the scene file camera otherwise
    pub fn reset_camera(&mut self) {
        self.camera = if !self.generated.is_empty() {
            Some(Camera::looking_at(
                Vec3::new(0.0, 5.0, 16.0),
                Vec3::ZERO,
                Vec3::Y,
                45f32.to_radians(),
            ))
        } else if !self.render_data.shapes.is_empty() {
            Some(Camera::new(&self.render_data.camera_data))
        } else {
            None
        };
    }

    fn destroy_generated(&mut self, gl: &glow::Context) {
        for mesh in std::mem::take(&mut self.generated) {
            mesh.destroy(gl);
        }
    }

    /// Draws the generated meshes into the bound scene targets
    fn draw_generated(&self, gl: &glow::Context, view: &Mat4, proj: &Mat4) {
        if self.generated.is_empty() {
            return;
        }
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
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);

            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }

        // Nothing to draw until a scene file has been loaded
        // And targets has been written
        let Some(camera) = &self.camera else { return };
        let Some(targets) = &mut self.targets else {
            return;
        };

        // Scene pass draws into the offscreen targets
        targets.resize(gl, vw, vh);
        // The background is picked in sRGB like the palette, so convert it to linear
        targets.bind_and_clear(gl, self.background.powf(2.2));

        unsafe {
            // Use the shader program
            gl.use_program(self.shader);

            // Get the view and projection matrices and set them in uniform
            let aspect = 1.0 / crate::ASPECT_RATIO;
            let view = camera.view_matrix();
            let proj = camera.proj_matrix(aspect, self.near_plane, self.far_plane);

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
            let camera_pos = camera.pos();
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

            self.draw_generated(gl, &view, &proj);
        }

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
    }

    pub fn scene_changed(&mut self, gl: &glow::Context, scene_file_path: &str) {
        let mut render_data = RenderData::default();
        if SceneParser::parse(scene_file_path, &mut render_data) {
            // Loading a scene resets the camera
            self.camera = Some(Camera::new(&render_data.camera_data));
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
