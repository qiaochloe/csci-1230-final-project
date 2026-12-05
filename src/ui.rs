use crate::procgen::asteroid::AsteroidParams;
use crate::procgen::place::PropParams;
use crate::procgen::theme::Theme;
use crate::settings::{Settings, ViewMode};

// Action requested by the sidebar UI that needs resources
pub enum UiAction {
    UploadFile,
    SaveImage,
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
    p1_value: i32,
    p2_value: i32,
    near_value: f64,
    far_value: f64,
    seed: u64,
    asteroid: AsteroidParams,
    props: PropParams,
}

impl MainWindow {
    pub fn new() -> Self {
        MainWindow {
            p1_value: 5,
            p2_value: 5,
            near_value: 0.1,
            far_value: 100.0,
            seed: 1,
            asteroid: AsteroidParams::random(1),
            props: PropParams::default().with_seed(1),
        }
    }

    // Applies the current widget state onto `settings`
    pub fn apply_defaults(&self, settings: &mut Settings) {
        settings.shape_parameter1 = self.p1_value;
        settings.shape_parameter2 = self.p2_value;
        settings.near_plane = self.near_value as f32;
        settings.far_plane = self.far_value as f32;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, settings: &mut Settings) -> UiResult {
        let mut actions = Vec::new();
        let mut settings_changed = false;

        ui.horizontal(|ui| {
            // A new seed or a Generate click rolls the sliders from the seed
            let mut roll = ui.button("Generate").clicked();
            ui.label("Seed:");
            roll |= ui.add(egui::DragValue::new(&mut self.seed)).changed();
            if roll {
                self.asteroid = AsteroidParams::random(self.seed);
                self.props = self.props.with_seed(self.seed);
                actions.push(UiAction::Generate(self.seed, self.asteroid, self.props));
            }
        });
        if ui.button("Reset Camera").clicked() {
            actions.push(UiAction::ResetCamera);
        }
        if ui.button("Upload Scene File").clicked() {
            actions.push(UiAction::UploadFile);
        }
        if ui.button("Save Image").clicked() {
            actions.push(UiAction::SaveImage);
        }

        // Each section folds under its heading so the sidebar stays short
        section(ui, "Asteroid", true, |ui| {
            if ui.checkbox(&mut settings.spin, "Spin").changed() {
                settings_changed = true;
            }
            let a = &mut self.asteroid;
            let mut changed = false;
            changed |= ui
                .add(egui::Slider::new(&mut a.lobes, 1..=4).text("Lobes"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.lobe_blend, 0.0..=0.6).text("Lobe Blend"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.elongation, 1.0..=2.0).text("Elongation"))
                .changed();
            changed |= ui.checkbox(&mut a.shelf, "Shelf").changed();
            changed |= ui.checkbox(&mut a.slab, "Slab").changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.terrace_steps, 0..=4).text("Terrace Steps"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.terrace_depth, 0.0..=0.2).text("Terrace Depth"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.craters, 0..=5).text("Craters"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.crater_size, 0.1..=0.5).text("Crater Size"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.crater_depth, 0.0..=0.3).text("Crater Depth"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.spots, 0..=30).text("Spots"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.knobs, 0..=20).text("Knobs"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.crust, 0.0..=0.1).text("Crust"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.crust_holes, 0.0..=1.0).text("Crust Holes"))
                .changed();
            changed |= ui.checkbox(&mut a.lava, "Lava Core").changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.brim, 0.0..=0.3).text("Brim"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut a.noise, 0.0..=0.1).text("Noise"))
                .changed();
            // Regenerate right away so the sliders feel live
            if changed {
                actions.push(UiAction::Generate(self.seed, *a, self.props));
            }
        });

        section(ui, "Structures", true, |ui| {
            let p = &mut self.props;
            let mut changed = false;
            egui::ComboBox::from_label("Theme")
                .selected_text(p.theme.name())
                .show_ui(ui, |ui| {
                    for theme in Theme::ALL {
                        changed |= ui
                            .selectable_value(&mut p.theme, theme, theme.name())
                            .changed();
                    }
                });
            changed |= ui
                .add(egui::Slider::new(&mut p.density, 0.0..=1.0).text("Density"))
                .changed();
            changed |= ui.checkbox(&mut p.pipes, "Pipes").changed();
            changed |= ui.checkbox(&mut p.patches, "Resource Patches").changed();
            if changed {
                actions.push(UiAction::Generate(self.seed, self.asteroid, *p));
            }
        });

        section(ui, "Tesselation", true, |ui| {
            ui.label("Parameter 1:");
            if ui
                .add(egui::Slider::new(&mut self.p1_value, 1..=25))
                .changed()
            {
                settings.shape_parameter1 = self.p1_value;
                settings_changed = true;
            }
            ui.label("Parameter 2:");
            if ui
                .add(egui::Slider::new(&mut self.p2_value, 1..=25))
                .changed()
            {
                settings.shape_parameter2 = self.p2_value;
                settings_changed = true;
            }
        });

        section(ui, "Camera", true, |ui| {
            ui.label("Near Plane:");
            if ui
                .add(egui::Slider::new(&mut self.near_value, 0.01..=10.0))
                .changed()
            {
                settings.near_plane = self.near_value as f32;
                settings_changed = true;
            }
            ui.label("Far Plane:");
            if ui
                .add(egui::Slider::new(&mut self.far_value, 10.0..=100.0))
                .changed()
            {
                settings.far_plane = self.far_value as f32;
                settings_changed = true;
            }
        });

        let post = &mut settings.post;
        ui.separator();
        egui::ComboBox::from_label("View")
            .selected_text(format!("{:?}", post.view_mode))
            .show_ui(ui, |ui| {
                for mode in [
                    ViewMode::Color,
                    ViewMode::Depth,
                    ViewMode::Normals,
                    ViewMode::Edges,
                    ViewMode::Bloom,
                ] {
                    settings_changed |= ui
                        .selectable_value(&mut post.view_mode, mode, format!("{mode:?}"))
                        .changed();
                }
            });

        section(ui, "Outlines", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.outline.enabled, "Enabled").changed();
            ui.label("Thickness:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.outline.thickness, 0.5..=4.0))
                .changed();
            ui.label("Normal Threshold:");
            settings_changed |= ui
                .add(
                    egui::Slider::new(&mut post.outline.normal_threshold, 0.05..=2.0)
                        .logarithmic(true),
                )
                .changed();
            ui.label("Lighten:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.outline.lighten, 0.0..=1.0))
                .changed();
        });

        section(ui, "Stars", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.stars.enabled, "Enabled").changed();
            ui.label("Density:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.stars.density, 0.0..=1.0))
                .changed();
        });

        section(ui, "Bloom", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.bloom.enabled, "Enabled").changed();
            ui.label("Threshold:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.threshold, 0.1..=8.0).logarithmic(true))
                .changed();
            ui.label("Intensity:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.intensity, 0.0..=2.0))
                .changed();
        });

        section(ui, "Tonemap", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.tonemap.enabled, "Enabled").changed();
            ui.label("Exposure:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.tonemap.exposure, 0.1..=8.0).logarithmic(true))
                .changed();
            settings_changed |= ui.checkbox(&mut post.tonemap.gamma, "Gamma 2.2").changed();
        });

        section(ui, "Color Grading", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.grade.enabled, "Enabled").changed();
            ui.horizontal(|ui| {
                if ui.button("Star Birbs").clicked() {
                    post.grade.star_birbs();
                    settings_changed = true;
                }
                if ui.button("Reset").clicked() {
                    post.grade.reset();
                    settings_changed = true;
                }
            });
            settings_changed |= rgb_sliders(ui, "Lift:", &mut post.grade.lift, -0.5..=0.5);
            settings_changed |= rgb_sliders(ui, "Gamma:", &mut post.grade.gamma, 0.2..=3.0);
            settings_changed |= rgb_sliders(ui, "Gain:", &mut post.grade.gain, 0.0..=2.0);
            ui.label("Saturation:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.grade.saturation, 0.0..=2.0))
                .changed();
            ui.label("Contrast:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.grade.contrast, 0.5..=2.0))
                .changed();
            ui.label("Vignette:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.grade.vignette, 0.0..=1.0))
                .changed();
        });

        UiResult {
            actions,
            settings_changed,
        }
    }
}

/// A heading that folds its contents away when clicked
fn section(ui: &mut egui::Ui, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(open)
        .show(ui, add);
}

/// One labeled slider per color channel. Returns whether any changed
fn rgb_sliders(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut [f32; 3],
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let mut changed = false;
    ui.label(label);
    for (channel, name) in value.iter_mut().zip(["R", "G", "B"]) {
        changed |= ui
            .add(egui::Slider::new(channel, range.clone()).text(name))
            .changed();
    }
    changed
}
