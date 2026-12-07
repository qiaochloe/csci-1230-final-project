use std::ops::RangeInclusive;

use egui::emath::Numeric;

use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::place::PropParams;
use crate::procgen::theme::Theme;
use crate::settings::{CameraMode, Settings, ShadowSettings, SunSettings, ViewMode};

// Action requested by the sidebar UI that needs resources
pub enum UiAction {
    SaveImage(u64),
    Generate(u64, AsteroidParams, PropParams),
    ResetCamera,
}

// Everything the UI pass produced this frame
pub struct UiResult {
    pub actions: Vec<UiAction>,
    pub settings_changed: bool,
}

// Sidebar widget state to keep settings in sync
pub struct MainWindow {
    seed: u64,
    asteroid: AsteroidParams,
    props: PropParams,
}

impl MainWindow {
    pub fn new() -> Self {
        MainWindow {
            seed: 1,
            asteroid: AsteroidParams::random(1, Theme::random(1)),
            props: PropParams::default().with_seed(1),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &mut Settings) -> UiResult {
        let mut actions = Vec::new();
        self.buttons(ui, &mut actions);

        // Each section folds under its heading so the sidebar stays short.
        // Shape and structure changes regenerate right away so the sliders
        // feel live
        let mut settings_changed = false;
        let mut regenerate = Form::section(ui, "Asteroid", true, |f| {
            // Spin only changes the view, so it does not regenerate
            settings_changed |= f.ui.checkbox(&mut settings.spin, "Spin").changed();
            self.asteroid_controls(f);
        });
        regenerate |= Form::section(ui, "Structures", true, |f| self.structure_controls(f));
        if regenerate {
            actions.push(UiAction::Generate(self.seed, self.asteroid, self.props));
        }
        settings_changed |= Self::render_controls(ui, settings);

        UiResult {
            actions,
            settings_changed,
        }
    }

    /// Generate, the seed, Reset Camera and Save Image
    fn buttons(&mut self, ui: &mut egui::Ui, actions: &mut Vec<UiAction>) {
        ui.horizontal(|ui| {
            // A new seed or a Generate click rolls the sliders from the seed
            let mut roll = ui.button("Generate").clicked();
            ui.label("Seed:");
            roll |= ui.add(egui::DragValue::new(&mut self.seed)).changed();
            if roll {
                self.props = self.props.with_seed(self.seed);
                self.asteroid = AsteroidParams::random(self.seed, self.props.theme);
                actions.push(UiAction::Generate(self.seed, self.asteroid, self.props));
            }
        });
        if ui.button("Reset Camera").clicked() {
            actions.push(UiAction::ResetCamera);
        }
        if ui.button("Save Image").clicked() {
            actions.push(UiAction::SaveImage(self.seed));
        }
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

    /// Camera, debug view and post-processing controls. Returns whether any
    /// changed
    fn render_controls(ui: &mut egui::Ui, settings: &mut Settings) -> bool {
        let mut changed = Form::section(ui, "Camera", true, |f| {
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

        changed |= Form::section(ui, "Lighting", true, |f| {
            let sun = &mut settings.sun;
            f.ui.label("Right drag or arrow keys move the sunlight");
            f.titled("Light Azimuth:", &mut sun.azimuth, 0.0..=360.0);
            f.titled(
                "Light Elevation:",
                &mut sun.elevation,
                SunSettings::MIN_ELEVATION..=SunSettings::MAX_ELEVATION,
            );
            f.check("Show Sun", &mut sun.show);

            let toon = &mut settings.toon;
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
        ui.separator();
        changed |= Form::new(ui).choice("View (0-5)", &mut post.view_mode, &ViewMode::ALL, |m| {
            format!("{m:?}")
        });

        changed |= Form::section(ui, "Outlines", false, |f| {
            let o = &mut post.outline;
            f.check("Enabled", &mut o.enabled);
            f.titled("Thickness:", &mut o.thickness, 0.5..=4.0);
            f.titled_log("Normal Threshold:", &mut o.normal_threshold, 0.05..=2.0);
            f.titled("Lighten:", &mut o.lighten, 0.0..=1.0);
        });

        changed |= Form::section(ui, "Stars", false, |f| {
            f.check("Enabled", &mut post.stars.enabled);
            f.titled("Density:", &mut post.stars.density, 0.0..=1.0);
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
