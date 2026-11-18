use std::collections::HashMap;
use std::time::Instant;

use glam::Vec2;
use glow::HasContext;
use winit::keyboard::KeyCode;

use crate::utils::sceneparser::{RenderData, SceneParser};

pub struct Realtime {
    // Tick Related Variables
    last_tick: Instant, // Stores time of the last tick, to compute delta time between frames

    // Input Related Variables
    mouse_down: bool,                // Stores state of left mouse button
    prev_mouse_pos: Vec2,            // Stores mouse position
    key_map: HashMap<KeyCode, bool>, // Stores whether keys are pressed or not

    // Device Correction Variables
    device_pixel_ratio: f64,

    // Scene Data
    render_data: RenderData,
}

impl Realtime {
    pub fn new() -> Self {
        let mut key_map = HashMap::new();
        key_map.insert(KeyCode::KeyW, false);
        key_map.insert(KeyCode::KeyA, false);
        key_map.insert(KeyCode::KeyS, false);
        key_map.insert(KeyCode::KeyD, false);
        key_map.insert(KeyCode::ControlLeft, false);
        key_map.insert(KeyCode::Space, false);

        // If you must use this function, do not edit anything above this
        Realtime {
            last_tick: Instant::now(),
            mouse_down: false,
            prev_mouse_pos: Vec2::new(0.0, 0.0),
            key_map,
            device_pixel_ratio: 1.0,
            render_data: RenderData::default(),
        }
    }

    // ================== Rendering the Scene!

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
            // Allows OpenGL to draw objects appropriately on top of one another
            gl.enable(glow::DEPTH_TEST);
            // Tells OpenGL to only draw the front face
            gl.enable(glow::CULL_FACE);
            // Tells OpenGL how big the screen is
            gl.viewport(
                0,
                0,
                (width as f64 * self.device_pixel_ratio) as i32,
                (height as f64 * self.device_pixel_ratio) as i32,
            );
        }

        // Students: anything requiring OpenGL calls when the program starts should be done here
    }

    // Called whenever the OpenGL context changes or by an update() request
    pub fn paint_gl(&mut self, _gl: &glow::Context) {
        // Students: anything requiring OpenGL calls every frame should be done here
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

        // Students: anything requiring OpenGL calls when the program starts should be done here
    }

    // Called on program exit
    pub fn finish(&mut self, _gl: &glow::Context) {
        // Students: anything requiring OpenGL calls when the program exits should be done here
    }

    pub fn scene_changed(&mut self, scene_file_path: &str) {
        let mut render_data = RenderData::default();
        if SceneParser::parse(scene_file_path, &mut render_data) {
            self.render_data = render_data;
        } else {
            eprintln!("Error loading scene: \"{}\".", scene_file_path);
        }
        // asks for a paint_gl() call to occur
    }

    pub fn settings_changed(&mut self) {
        // asks for a paint_gl() call to occur
    }

    // ================== Camera Movement!

    pub fn key_press_event(&mut self, key: KeyCode) {
        self.key_map.insert(key, true);
    }

    pub fn key_release_event(&mut self, key: KeyCode) {
        self.key_map.insert(key, false);
    }

    pub fn mouse_press_event(&mut self, x: f32, y: f32) {
        self.mouse_down = true;
        self.prev_mouse_pos = Vec2::new(x, y);
    }

    pub fn mouse_release_event(&mut self) {
        self.mouse_down = false;
    }

    pub fn mouse_move_event(&mut self, x: f32, y: f32) {
        if self.mouse_down {
            let pos_x = x;
            let pos_y = y;
            let delta_x = pos_x - self.prev_mouse_pos.x;
            let delta_y = pos_y - self.prev_mouse_pos.y;
            self.prev_mouse_pos = Vec2::new(pos_x, pos_y);

            // Use delta_x and delta_y here to rotate

            let _ = (delta_x, delta_y);
            // asks for a paint_gl() call to occur
        }
    }

    pub fn timer_event(&mut self) {
        let elapsed = self.last_tick.elapsed();
        let delta_time = elapsed.as_secs_f32();
        self.last_tick = Instant::now();

        // Use delta_time and self.key_map here to move around

        let _ = delta_time;
        // asks for a paint_gl() call to occur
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
