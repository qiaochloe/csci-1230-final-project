use crate::settings::{Settings, ViewMode};

// Action requested by the sidebar UI that needs resources
pub enum UiAction {
    UploadFile,
    SaveImage,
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
}

impl MainWindow {
    pub fn new() -> Self {
        MainWindow {
            p1_value: 5,
            p2_value: 5,
            near_value: 0.1,
            far_value: 100.0,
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

        if ui.button("Upload Scene File").clicked() {
            actions.push(UiAction::UploadFile);
        }
        if ui.button("Save Image").clicked() {
            actions.push(UiAction::SaveImage);
        }

        // Each section folds under its heading so the sidebar stays short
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
            ui.label("Depth Threshold:");
            settings_changed |= ui
                .add(
                    egui::Slider::new(&mut post.outline.depth_threshold, 0.01..=1.0)
                        .logarithmic(true),
                )
                .changed();
            ui.label("Normal Threshold:");
            settings_changed |= ui
                .add(
                    egui::Slider::new(&mut post.outline.normal_threshold, 0.05..=2.0)
                        .logarithmic(true),
                )
                .changed();
            ui.label("Darken:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.outline.darken, 0.0..=1.0))
                .changed();
        });

        section(ui, "Bloom", false, |ui| {
            settings_changed |= ui.checkbox(&mut post.bloom.enabled, "Enabled").changed();
            ui.label("Threshold:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.threshold, 0.1..=8.0).logarithmic(true))
                .changed();
            ui.label("Knee:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.knee, 0.0..=1.0))
                .changed();
            ui.label("Intensity:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.intensity, 0.0..=2.0))
                .changed();
            ui.label("Radius:");
            settings_changed |= ui
                .add(egui::Slider::new(&mut post.bloom.radius, 0.5..=3.0))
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
