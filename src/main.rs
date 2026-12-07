use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glutin::config::ConfigTemplateBuilder;
use glutin::context::{ContextApi, ContextAttributesBuilder, GlProfile, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{SurfaceAttributesBuilder, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId};

use star_birbs::ASPECT_RATIO;
use star_birbs::realtime::Realtime;
use star_birbs::settings::Settings;
use star_birbs::ui::{MainWindow, UiAction};
use star_birbs::utils::aspect_ratio::apply_aspect_ratio;

struct App {
    window: Option<Window>,
    gl_context: Option<glutin::context::PossiblyCurrentContext>,
    gl_surface: Option<glutin::surface::Surface<WindowSurface>>,
    gl: Option<Arc<glow::Context>>,

    egui_ctx: egui::Context,
    egui_winit_state: Option<egui_winit::State>,
    egui_painter: Option<egui_glow::Painter>,

    realtime: Realtime,
    settings: Settings,
    main_window: MainWindow,

    device_pixel_ratio: f64,
    last_tick: Instant,
    cursor_pos: (f32, f32),
    modifiers: ModifiersState,
}

impl App {
    fn new() -> Self {
        App {
            window: None,
            gl_context: None,
            gl_surface: None,
            gl: None,
            egui_ctx: egui::Context::default(),
            egui_winit_state: None,
            egui_painter: None,
            realtime: Realtime::new(),
            settings: Settings::new(),
            main_window: MainWindow::new(),

            device_pixel_ratio: 1.0,
            last_tick: Instant::now(),
            cursor_pos: (0.0, 0.0),
            modifiers: ModifiersState::empty(),
        }
    }

    /// Hands the settings to the renderer after input changed them
    fn sync_settings(&mut self) {
        if let Some(gl) = &self.gl {
            self.realtime.settings_changed(gl, &self.settings);
        }
    }

    fn handle_ui_action(&mut self, action: UiAction, gl: &glow::Context, width: i32, height: i32) {
        match action {
            UiAction::Generate(seed, params, props) => {
                self.realtime.generate(gl, seed, &params, &props)
            }
            UiAction::ResetCamera => self.realtime.reset_camera(),
            UiAction::UploadFile => {
                // Get abs path of scene file
                let dialog = rfd::FileDialog::new()
                    .add_filter("Scene Files", &["json"])
                    .set_directory(
                        std::env::current_dir()
                            .unwrap_or_default()
                            .join("scenefiles")
                            .join("realtime")
                            .join("required"),
                    );
                if let Some(path) = dialog.pick_file() {
                    println!("Loaded scenefile: \"{}\".", path.display());
                    self.settings.scene_file_path = path.to_string_lossy().into_owned();
                    self.realtime
                        .scene_changed(gl, &self.settings.scene_file_path);
                } else {
                    println!("Failed to load null scenefile.");
                }
            }
            UiAction::SaveImage => {
                if self.settings.scene_file_path.is_empty() {
                    println!("No scene file loaded.");
                    return;
                }
                let scene_name = std::path::Path::new(&self.settings.scene_file_path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let dialog = rfd::FileDialog::new()
                    .add_filter("Image Files", &["png"])
                    .set_file_name(&scene_name)
                    .set_directory(
                        std::env::current_dir()
                            .unwrap_or_default()
                            .join("student_outputs"),
                    );
                if let Some(path) = dialog.save_file() {
                    println!("Saving image to: \"{}\".", path.display());
                    self.realtime
                        .save_viewport_image(gl, width, height, &path.to_string_lossy());
                }
            }
        }
    }
}

impl ApplicationHandler<()> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_attributes = WindowAttributes::default()
            .with_title("Star Birbs at Brown")
            .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0));

        let template = ConfigTemplateBuilder::new();
        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));

        let (window, gl_config) = display_builder
            .build(event_loop, template, |configs| {
                configs
                    .reduce(|accum, config| {
                        if config.num_samples() > accum.num_samples() {
                            config
                        } else {
                            accum
                        }
                    })
                    .unwrap()
            })
            .expect("failed to build window/config");
        let window = window.expect("failed to create window");

        let raw_window_handle = window.window_handle().ok().map(|h| h.as_raw());
        let gl_display = gl_config.display();

        // GL 4.1 core profile, matching the C++ stencil's QSurfaceFormat
        let context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(4, 1))))
            .with_profile(GlProfile::Core)
            .build(raw_window_handle);

        let not_current_context = unsafe {
            gl_display
                .create_context(&gl_config, &context_attributes)
                .expect("failed to create GL context")
        };

        let attrs = window
            .build_surface_attributes(SurfaceAttributesBuilder::<WindowSurface>::new())
            .unwrap();
        let gl_surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &attrs)
                .expect("failed to create GL surface")
        };

        let gl_context = not_current_context
            .make_current(&gl_surface)
            .expect("failed to make GL context current");

        let gl = unsafe {
            glow::Context::from_loader_function(|s| {
                let s = std::ffi::CString::new(s).unwrap();
                gl_display.get_proc_address(&s) as *const _
            })
        };
        let gl = Arc::new(gl);

        self.device_pixel_ratio = window.scale_factor();

        let size = window
            .inner_size()
            .to_logical::<f64>(self.device_pixel_ratio);
        self.realtime.init_gl(
            &gl,
            size.width as i32,
            size.height as i32,
            self.device_pixel_ratio,
        );

        self.main_window.apply_defaults(&mut self.settings);
        self.realtime.settings_changed(&gl, &self.settings);

        let egui_painter = egui_glow::Painter::new(gl.clone(), "", None, false)
            .expect("failed to create egui painter");
        let egui_winit_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            event_loop,
            Some(self.device_pixel_ratio as f32),
            window.theme(),
            None,
        );

        self.window = Some(window);
        self.gl_context = Some(gl_context);
        self.gl_surface = Some(gl_surface);
        self.gl = Some(gl);
        self.egui_painter = Some(egui_painter);
        self.egui_winit_state = Some(egui_winit_state);
        self.last_tick = Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = &self.window else { return };
        if window.id() != window_id {
            return;
        }

        let egui_consumed = match &mut self.egui_winit_state {
            Some(state) => state.on_window_event(window, &event).consumed,
            None => false,
        };

        match event {
            WindowEvent::CloseRequested => {
                if let (Some(gl), Some(_)) = (&self.gl, &self.window) {
                    self.realtime.finish(gl);
                }
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let (Some(gl), Some(surface), Some(context)) =
                    (&self.gl, &self.gl_surface, &self.gl_context)
                {
                    if size.width > 0 && size.height > 0 {
                        surface.resize(
                            context,
                            NonZeroU32::new(size.width).unwrap(),
                            NonZeroU32::new(size.height).unwrap(),
                        );
                        let logical = size.to_logical::<f64>(self.device_pixel_ratio);
                        self.realtime
                            .resize_gl(gl, logical.width as i32, logical.height as i32);
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // Keys pressed with Cmd are shortcuts, not camera movement.
                // winit has no File menu, so Cmd-W is handled here
                if self.modifiers.super_key() {
                    if event.state == ElementState::Pressed
                        && event.physical_key == PhysicalKey::Code(KeyCode::KeyW)
                    {
                        if let Some(gl) = &self.gl {
                            self.realtime.finish(gl);
                        }
                        event_loop.exit();
                    }
                    return;
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    match event.state {
                        // Keys typed into a sidebar field, like the seed,
                        // are not shortcuts
                        ElementState::Pressed if !self.egui_ctx.wants_keyboard_input() => {
                            if self
                                .realtime
                                .key_press_event(code, event.repeat, &mut self.settings)
                            {
                                self.sync_settings();
                            }
                        }
                        ElementState::Pressed => {}
                        ElementState::Released => self.realtime.key_release_event(code),
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed if !egui_consumed => {
                    self.realtime
                        .mouse_press_event(button, self.cursor_pos.0, self.cursor_pos.1);
                }
                ElementState::Released => self.realtime.mouse_release_event(button),
                ElementState::Pressed => {}
            },
            WindowEvent::MouseWheel { delta, .. } if !egui_consumed => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    // Trackpads report pixels. About 50 make one wheel step
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                };
                self.realtime.wheel_event(steps);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x as f32, position.y as f32);
                if self.realtime.mouse_move_event(
                    position.x as f32,
                    position.y as f32,
                    &mut self.settings,
                ) {
                    self.sync_settings();
                }
            }
            WindowEvent::Focused(false) => self.realtime.focus_lost(),
            WindowEvent::RedrawRequested => {
                self.redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // Stores timer which attempts to run ~60 times per second
        if self.last_tick.elapsed() >= Duration::from_millis(1000 / 60) {
            self.realtime.timer_event();
            self.last_tick = Instant::now();
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}

impl App {
    fn redraw(&mut self) {
        if self.window.is_none() || self.gl.is_none() {
            return;
        }
        // Clone the owned Arc so later &mut self calls (e.g. handling a UI
        // action) don't conflict with holding a borrow of self.gl.
        let gl = self.gl.clone().unwrap();

        let raw_input = self
            .egui_winit_state
            .as_mut()
            .expect("egui state missing")
            .take_egui_input(self.window.as_ref().unwrap());

        let mut actions = Vec::new();
        let mut sidebar_width = 0.0f32;
        let full_output = self.egui_ctx.clone().run(raw_input, |ctx| {
            let panel_response = egui::SidePanel::left("sidebar").show(ctx, |ui| {
                // Scrolls when the sections do not fit in the window
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let result = self.main_window.ui(ui, &mut self.settings);
                    actions.extend(result.actions);
                    if result.settings_changed {
                        self.realtime.settings_changed(&gl, &self.settings);
                    }
                });
            });
            sidebar_width = panel_response.response.rect.width();
        });

        let size = self.window.as_ref().unwrap().inner_size();
        let sidebar_px = sidebar_width * full_output.pixels_per_point;
        let available_w = (size.width as f32 - sidebar_px).max(1.0);
        let available_h = size.height as f32;
        let (viewport_w, viewport_h) = apply_aspect_ratio(available_w, available_h, ASPECT_RATIO);
        let viewport_x = sidebar_px + (available_w - viewport_w) / 2.0;
        // Centered vertically, so this is the gap at the top and the bottom
        let viewport_y = (available_h - viewport_h) / 2.0;
        unsafe {
            use glow::HasContext;
            gl.viewport(
                viewport_x as i32,
                viewport_y as i32,
                viewport_w as i32,
                viewport_h as i32,
            );
        }
        self.realtime
            .set_view_rect(viewport_x, viewport_y, viewport_w, viewport_h);

        self.realtime.paint_gl(&gl);

        for action in actions {
            self.handle_ui_action(action, &gl, viewport_w as i32, viewport_h as i32);
        }

        if let Some(state) = &mut self.egui_winit_state {
            state
                .handle_platform_output(self.window.as_ref().unwrap(), full_output.platform_output);
        }

        let clipped_primitives = self
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        if let Some(painter) = &mut self.egui_painter {
            let size = self.window.as_ref().unwrap().inner_size();
            painter.paint_and_update_textures(
                [size.width, size.height],
                full_output.pixels_per_point,
                &clipped_primitives,
                &full_output.textures_delta,
            );
        }

        self.gl_surface
            .as_ref()
            .unwrap()
            .swap_buffers(self.gl_context.as_ref().unwrap())
            .expect("failed to swap buffers");
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).expect("event loop failed");
}
