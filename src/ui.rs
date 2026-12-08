use std::ops::RangeInclusive;

use egui::emath::Numeric;

use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::noise::Rng;
use crate::procgen::place::PropParams;
use crate::procgen::theme::Theme;
use crate::settings::{CameraMode, Settings, ShadowSettings, SunSettings, ViewMode};

// Action requested by the sidebar UI that needs resources
pub enum UiAction {
    SaveImage(String),
    Generate(u64, AsteroidParams, PropParams),
    ResetCamera,
}

// Everything the UI pass produced this frame
pub struct UiResult {
    pub actions: Vec<UiAction>,
    pub settings_changed: bool,
}

/// The two generation toggles in the Basic section. Turning one off hides
/// its features without touching the Advanced sliders, so they come back
/// as they were
struct Demo {
    terrain: bool,
    structures: bool,
}

impl Demo {
    /// Hides craters and the other surface detail when `terrain` is off
    fn asteroid(&self, mut a: AsteroidParams) -> AsteroidParams {
        if !self.terrain {
            a.craters = 0;
            a.spots = 0;
            a.knobs = 0;
            a.terrace_steps = 0;
            a.slab = false;
        }
        a
    }

    /// Removes every prop and pipe when `structures` is off
    fn props(&self, mut p: PropParams) -> PropParams {
        if !self.structures {
            p.structures = false;
            p.pipes = false;
        }
        p
    }
}

// Sidebar widget state to keep settings in sync
pub struct MainWindow {
    /// The word typed as the seed, and its hash
    seed_text: String,
    seed: u64,
    asteroid: AsteroidParams,
    props: PropParams,
    demo: Demo,
}

impl MainWindow {
    pub fn new() -> Self {
        let seed_text = "a".to_string();
        let seed = Rng::seed_from_text(&seed_text);
        MainWindow {
            seed_text,
            seed,
            asteroid: AsteroidParams::random(seed, Theme::random(seed)),
            props: PropParams::default().with_seed(seed),
            demo: Demo {
                terrain: true,
                structures: true,
            },
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &mut Settings) -> UiResult {
        let mut actions = Vec::new();

        // Basic holds a short walkthrough for the demo. Each toggle adds
        // one feature on top of a bare asteroid
        ui.heading("Basic");
        self.seed_controls(ui, &mut actions);
        let mut f = Form::new(ui);
        let regenerate = f.check("Terrain", &mut self.demo.terrain)
            | f.check("Structures", &mut self.demo.structures);
        let mut settings_changed = Self::basic_render_controls(&mut f, settings);
        let mut regenerate = regenerate;
        ui.horizontal(|ui| {
            if ui.button("Reset Camera").clicked() {
                actions.push(UiAction::ResetCamera);
            }
            if ui.button("Clear All").clicked() {
                self.demo.terrain = false;
                self.demo.structures = false;
                Self::clear_render(settings);
                regenerate = true;
                settings_changed = true;
            }
            if ui.button("Save Image").clicked() {
                actions.push(UiAction::SaveImage(self.seed_text.trim().to_string()));
            }
        });

        // Advanced holds every slider. Each section folds under its heading
        // so the sidebar stays short. Shape and structure changes regenerate
        // right away so the sliders feel live
        ui.separator();
        ui.horizontal(|ui| {
            ui.heading("Advanced");
            if ui.button("Reset").clicked() {
                self.reset_advanced();
                settings.reset_advanced();
                regenerate = true;
                settings_changed = true;
            }
        });
        let mut regenerate_advanced =
            Form::section(ui, "Asteroid", false, |f| self.asteroid_controls(f));
        regenerate_advanced |=
            Form::section(ui, "Structures", false, |f| self.structure_controls(f));
        settings_changed |= Self::render_controls(ui, settings);

        if regenerate || regenerate_advanced {
            actions.push(self.generate_action());
        }
        UiResult {
            actions,
            settings_changed,
        }
    }

    /// Asks for the asteroid with the Basic toggles applied
    fn generate_action(&self) -> UiAction {
        let asteroid = self.demo.asteroid(self.asteroid);
        let props = self.demo.props(self.props);
        UiAction::Generate(self.seed, asteroid, props)
    }

    /// Puts every Advanced slider back to what the seed rolls
    fn reset_advanced(&mut self) {
        self.props = PropParams::default().with_seed(self.seed);
        self.asteroid = AsteroidParams::random(self.seed, self.props.theme);
    }

    /// Turns off every render feature that has a Basic toggle
    fn clear_render(settings: &mut Settings) {
        let post = &mut settings.post;
        settings.toon.enabled = false;
        settings.shadow.enabled = false;
        post.outline.enabled = false;
        post.tonemap.enabled = false;
        post.bloom.enabled = false;
        post.grade.enabled = false;
        post.stars.enabled = false;
        settings.sun.show = false;
    }

    /// Generate and the seed
    fn seed_controls(&mut self, ui: &mut egui::Ui, actions: &mut Vec<UiAction>) {
        ui.horizontal(|ui| {
            // Pressing Enter on the seed or clicking Generate rolls the
            // sliders from the seed
            let mut roll = ui.button("Generate").clicked();
            ui.label("Seed:");
            let field = egui::TextEdit::singleline(&mut self.seed_text).desired_width(80.0);
            let response = ui.add(field);
            roll |= response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if roll {
                self.seed = Rng::seed_from_text(&self.seed_text);
                self.props = self.props.with_seed(self.seed);
                self.asteroid = AsteroidParams::random(self.seed, self.props.theme);
                actions.push(self.generate_action());
            }
        });
    }

    /// One toggle per rendering feature, the buffer view and the sun. They
    /// edit the same settings as Advanced, so both stay in sync
    fn basic_render_controls(f: &mut Form, settings: &mut Settings) -> bool {
        let post = &mut settings.post;
        f.check("Toon Shading", &mut settings.toon.enabled);
        f.check("Shadows", &mut settings.shadow.enabled);
        f.check("Outlines", &mut post.outline.enabled);
        // HDR is only visible once bloom pushes colors past 1 and the
        // tonemap brings them back, so they share one toggle
        let mut hdr = post.tonemap.enabled && post.bloom.enabled;
        if f.check("HDR and Bloom", &mut hdr) {
            post.tonemap.enabled = hdr;
            post.bloom.enabled = hdr;
        }
        f.check("Color Grading", &mut post.grade.enabled);
        // The sky is one feature in the demo, so stars and the sun disc
        // share one toggle
        let mut sky = post.stars.enabled && settings.sun.show;
        if f.check("Stars and Sun", &mut sky) {
            post.stars.enabled = sky;
            settings.sun.show = sky;
        }
        f.choice("Buffer View", &mut post.view_mode, &ViewMode::ALL, |m| {
            format!("{m:?}")
        });
        f.slider("Sun", &mut settings.sun.azimuth, 0.0..=360.0);
        f.changed
    }

    /// Shape controls
    fn asteroid_controls(&mut self, f: &mut Form) {
        let a = &mut self.asteroid;
        f.slider("Lobes", &mut a.lobes, 1..=4);
        f.slider("Lobe Blend", &mut a.lobe_blend, 0.0..=0.6);
        f.slider("Elongation", &mut a.elongation, 1.0..=2.0);
        f.check("Shelf", &mut a.shelf);
        f.check("Slab", &mut a.slab);
        f.slider("Terrace Steps", &mut a.terrace_steps, 0..=4);
        f.slider("Terrace Depth", &mut a.terrace_depth, 0.0..=0.2);
        f.slider("Craters", &mut a.craters, 0..=5);
        f.slider("Crater Size", &mut a.crater_size, 0.1..=0.5);
        f.slider("Crater Depth", &mut a.crater_depth, 0.0..=0.3);
        f.slider("Spots", &mut a.spots, 0..=30);
        f.slider("Knobs", &mut a.knobs, 0..=20);
        f.slider("Crust", &mut a.crust, 0.0..=0.1);
        f.slider("Crust Holes", &mut a.crust_holes, 0.0..=1.0);
        f.check("Lava Core", &mut a.lava);
        f.slider("Brim", &mut a.brim, 0.0..=0.3);
        f.slider("Noise", &mut a.noise, 0.0..=0.1);
    }

    /// Theme and structure controls
    fn structure_controls(&mut self, f: &mut Form) {
        let p = &mut self.props;
        // The theme also decides the rock colors and the lava core
        if f.choice("Theme", &mut p.theme, &Theme::ALL, |t| t.name().to_string()) {
            self.asteroid = AsteroidParams::random(self.seed, p.theme);
        }
        f.slider("Density", &mut p.density, 0.0..=1.0);
        f.check("Pipes", &mut p.pipes);
        f.check("Resource Patches", &mut p.patches);
    }

    /// Every camera, lighting, post-processing and debug view control. Returns
    /// whether any changed
    fn render_controls(ui: &mut egui::Ui, settings: &mut Settings) -> bool {
        let mut changed = Form::section(ui, "Camera", false, |f| {
            f.check("Spin", &mut settings.spin);
            let mode = &mut settings.camera_mode;
            let mut switched = false;
            f.ui.horizontal(|ui| {
                switched |= ui.radio_value(mode, CameraMode::Orbit, "Orbit").changed();
                switched |= ui
                    .radio_value(mode, CameraMode::FirstPerson, "First Person")
                    .changed();
            });
            f.track(switched);
            f.ui.label(match *mode {
                CameraMode::Orbit => "Drag to rotate, scroll to zoom. C switches mode",
                CameraMode::FirstPerson => {
                    "WASD to move, Space and Ctrl for up and down, drag to look. C switches mode"
                }
            });
            f.titled("Near Plane:", &mut settings.near_plane, 0.01..=10.0);
            f.titled("Far Plane:", &mut settings.far_plane, 10.0..=100.0);
        });

        changed |= Form::section(ui, "Lighting", false, |f| {
            let sun = &mut settings.sun;
            f.titled("Light Azimuth:", &mut sun.azimuth, 0.0..=360.0);
            f.titled(
                "Light Elevation:",
                &mut sun.elevation,
                SunSettings::MIN_ELEVATION..=SunSettings::MAX_ELEVATION,
            );
            f.check("Show Sun", &mut sun.show);

            let toon = &mut settings.toon;
            f.check("Toon Shading", &mut toon.enabled);
            f.slider("Lit Bands", &mut toon.bands, 1..=4);
            f.titled("Shadow Band Threshold:", &mut toon.threshold, 0.0..=0.9);
            f.titled("Rim Light:", &mut toon.rim_strength, 0.0..=2.0);
            f.titled("Emissive Strength:", &mut toon.emissive_strength, 0.0..=4.0);
        });

        changed |= Form::section(ui, "Shadows", false, |f| {
            let shadow = &mut settings.shadow;
            f.check("Enabled", &mut shadow.enabled);
            f.choice(
                "Map Size",
                &mut shadow.map_size,
                &ShadowSettings::MAP_SIZES,
                |size| size.to_string(),
            );
            f.slider(
                "Soft Edge (PCF)",
                &mut shadow.pcf_radius,
                0..=ShadowSettings::MAX_PCF_RADIUS,
            );
            f.check("Cull Front Faces", &mut shadow.cull_front);
            f.titled_log("Bias Min:", &mut shadow.bias_min, 0.0..=0.01);
            f.titled_log("Bias Slope:", &mut shadow.bias_slope, 0.0..=0.05);
        });

        let post = &mut settings.post;

        changed |= Form::section(ui, "Outlines", false, |f| {
            let o = &mut post.outline;
            f.check("Enabled", &mut o.enabled);
            f.titled("Thickness:", &mut o.thickness, 0.5..=4.0);
            f.titled_log("Normal Threshold:", &mut o.normal_threshold, 0.05..=2.0);
            f.titled("Lighten:", &mut o.lighten, 0.0..=1.0);
        });

        changed |= Form::section(ui, "Bloom", false, |f| {
            f.check("Enabled", &mut post.bloom.enabled);
            f.titled_log("Threshold:", &mut post.bloom.threshold, 0.1..=8.0);
            f.titled("Intensity:", &mut post.bloom.intensity, 0.0..=2.0);
        });

        changed |= Form::section(ui, "Tonemap", false, |f| {
            f.check("Enabled", &mut post.tonemap.enabled);
            f.titled_log("Exposure:", &mut post.tonemap.exposure, 0.1..=8.0);
            f.check("Gamma 2.2", &mut post.tonemap.gamma);
        });

        changed |= Form::section(ui, "Color Grading", false, |f| {
            let g = &mut post.grade;
            f.check("Enabled", &mut g.enabled);
            f.ui.horizontal(|ui| {
                if ui.button("Star Birbs").clicked() {
                    g.star_birbs();
                    f.changed = true;
                }
                if ui.button("Reset").clicked() {
                    g.reset();
                    f.changed = true;
                }
            });
            f.rgb("Lift:", &mut g.lift, -0.5..=0.5);
            f.rgb("Gamma:", &mut g.gamma, 0.2..=3.0);
            f.rgb("Gain:", &mut g.gain, 0.0..=2.0);
            f.titled("Saturation:", &mut g.saturation, 0.0..=2.0);
            f.titled("Contrast:", &mut g.contrast, 0.5..=2.0);
            f.titled("Vignette:", &mut g.vignette, 0.0..=1.0);
        });

        changed |= Form::section(ui, "Stars", false, |f| {
            f.check("Enabled", &mut post.stars.enabled);
            f.titled("Density:", &mut post.stars.density, 0.0..=1.0);
        });

        changed |= Form::section(ui, "Debug", false, |f| {
            f.choice("View (0-5)", &mut post.view_mode, &ViewMode::ALL, |m| {
                format!("{m:?}")
            });
        });

        changed
    }
}

/// Adds controls to a `Ui` and remembers whether any of them changed. Each
/// control also returns whether it changed
struct Form<'a> {
    ui: &'a mut egui::Ui,
    changed: bool,
}

impl<'a> Form<'a> {
    fn new(ui: &'a mut egui::Ui) -> Self {
        Form { ui, changed: false }
    }

    /// A heading that folds its controls away when clicked. Returns whether
    /// any control inside changed
    fn section(ui: &mut egui::Ui, title: &str, open: bool, add: impl FnOnce(&mut Form)) -> bool {
        egui::CollapsingHeader::new(title)
            .default_open(open)
            .show(ui, |ui| {
                let mut form = Form::new(ui);
                add(&mut form);
                form.changed
            })
            .body_returned
            .unwrap_or(false)
    }

    /// Records whether a control changed and passes it through
    fn track(&mut self, changed: bool) -> bool {
        self.changed |= changed;
        changed
    }

    /// A slider with its label on the right
    fn slider<N: Numeric>(&mut self, label: &str, value: &mut N, range: RangeInclusive<N>) -> bool {
        let changed = self
            .ui
            .add(egui::Slider::new(value, range).text(label))
            .changed();
        self.track(changed)
    }

    /// A slider with its label on the line above
    fn titled(&mut self, label: &str, value: &mut f32, range: RangeInclusive<f32>) -> bool {
        self.ui.label(label);
        let changed = self.ui.add(egui::Slider::new(value, range)).changed();
        self.track(changed)
    }

    /// A logarithmic slider with its label on the line above
    fn titled_log(&mut self, label: &str, value: &mut f32, range: RangeInclusive<f32>) -> bool {
        self.ui.label(label);
        let slider = egui::Slider::new(value, range).logarithmic(true);
        let changed = self.ui.add(slider).changed();
        self.track(changed)
    }

    fn check(&mut self, label: &str, value: &mut bool) -> bool {
        let changed = self.ui.checkbox(value, label).changed();
        self.track(changed)
    }

    /// A drop down that picks one of `options`, shown by `name`
    fn choice<T: Copy + PartialEq>(
        &mut self,
        label: &str,
        value: &mut T,
        options: &[T],
        name: impl Fn(T) -> String,
    ) -> bool {
        let mut changed = false;
        egui::ComboBox::from_label(label)
            .selected_text(name(*value))
            .show_ui(self.ui, |ui| {
                for &option in options {
                    changed |= ui.selectable_value(value, option, name(option)).changed();
                }
            });
        self.track(changed)
    }

    /// One labeled slider per color channel
    fn rgb(&mut self, label: &str, value: &mut [f32; 3], range: RangeInclusive<f32>) -> bool {
        self.ui.label(label);
        let mut changed = false;
        for (channel, name) in value.iter_mut().zip(["R", "G", "B"]) {
            changed |= self
                .ui
                .add(egui::Slider::new(channel, range.clone()).text(name))
                .changed();
        }
        self.track(changed)
    }
}
