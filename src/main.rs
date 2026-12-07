use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glutin::prelude::*;
use glutin::surface::WindowSurface;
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
use star_birbs::utils::gl_window::GlWindow;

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

    fn handle_ui_action(&mut self, action: UiAction, gl: &glow::Context, width: i32, height: i32) {
        match action {
            UiAction::Generate(seed, params, props) => {
                self.realtime.generate(gl, seed, &params, &props)
            }
            UiAction::ResetCamera => self.realtime.reset_camera(),
            UiAction::SaveImage(seed) => {
                let dialog = rfd::FileDialog::new()
                    .add_filter("Image Files", &["png"])
                    .set_file_name(format!("asteroid-{seed}"))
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

        let GlWindow {
            window,
            context: gl_context,
            surface: gl_surface,
            gl,
        } = GlWindow::new(event_loop, window_attributes);
        let gl = Arc::new(gl);

        self.device_pixel_ratio = window.scale_factor();

        self.realtime.init_gl(&gl, &self.settings);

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
            WindowEvent::CloseRequested => self.quit(event_loop),
            WindowEvent::Resized(size) => {
                if let (Some(surface), Some(context), Some(w), Some(h)) = (
                    &self.gl_surface,
                    &self.gl_context,
                    NonZeroU32::new(size.width),
                    NonZeroU32::new(size.height),
                ) {
                    surface.resize(context, w, h);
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
                        self.quit(event_loop);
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
                                self.realtime.settings_changed(&self.settings);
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
                    self.realtime.settings_changed(&self.settings);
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
        // Clone the owned Arc so later &mut self calls (e.g. handling a UI
        // action) don't conflict with holding a borrow of self.gl.
        let (Some(gl), Some(_)) = (self.gl.clone(), &self.window) else {
            return;
        };
        let (output, actions, sidebar_width) = self.run_ui();
        let (viewport_w, viewport_h) =
            self.set_viewport(&gl, sidebar_width * output.pixels_per_point);

        self.realtime.paint_gl(&gl);
        for action in actions {
            self.handle_ui_action(action, &gl, viewport_w, viewport_h);
        }
        self.paint_ui(output);

        self.gl_surface
            .as_ref()
            .unwrap()
            .swap_buffers(self.gl_context.as_ref().unwrap())
            .expect("failed to swap buffers");
    }

    /// Lays out the sidebar. Returns egui's output, the actions the user
    /// asked for, and the sidebar width in points
    fn run_ui(&mut self) -> (egui::FullOutput, Vec<UiAction>, f32) {
        let raw_input = self
            .egui_winit_state
            .as_mut()
            .expect("egui state missing")
            .take_egui_input(self.window.as_ref().unwrap());

        let mut actions = Vec::new();
        let mut sidebar_width = 0.0f32;
        let output = self.egui_ctx.clone().run(raw_input, |ctx| {
            let panel_response = egui::SidePanel::left("sidebar").show(ctx, |ui| {
                // Scrolls when the sections do not fit in the window
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let result = self.main_window.ui(ui, &mut self.settings);
                    actions.extend(result.actions);
                    if result.settings_changed {
                        self.realtime.settings_changed(&self.settings);
                    }
                });
            });
            sidebar_width = panel_response.response.rect.width();
        });
        (output, actions, sidebar_width)
    }

    /// Centers the largest viewport with the fixed aspect ratio in the space
    /// right of the sidebar. Returns its size in pixels
    fn set_viewport(&mut self, gl: &glow::Context, sidebar_px: f32) -> (i32, i32) {
        let size = self.window.as_ref().unwrap().inner_size();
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
        // Mouse positions are measured from the top left of the window
        self.realtime
            .set_view_rect(viewport_x, viewport_y, viewport_w, viewport_h);
        (viewport_w as i32, viewport_h as i32)
    }

    /// Draws the sidebar on top of the scene
    fn paint_ui(&mut self, output: egui::FullOutput) {
        let window = self.window.as_ref().unwrap();
        if let Some(state) = &mut self.egui_winit_state {
            state.handle_platform_output(window, output.platform_output);
        }
        let clipped_primitives = self
            .egui_ctx
            .tessellate(output.shapes, output.pixels_per_point);
        if let Some(painter) = &mut self.egui_painter {
            let size = window.inner_size();
            painter.paint_and_update_textures(
                [size.width, size.height],
                output.pixels_per_point,
                &clipped_primitives,
                &output.textures_delta,
            );
        }
    }

    /// Frees GPU resources and closes the app
    fn quit(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(gl) = &self.gl {
            self.realtime.finish(gl);
        }
        event_loop.exit();
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new();
    event_loop.run_app(&mut app).expect("event loop failed");
}
