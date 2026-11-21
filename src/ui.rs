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

        ui.heading("Tesselation");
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

        ui.heading("Camera");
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

        ui.heading("Post Processing");
        let post = &mut settings.post;
        egui::ComboBox::from_label("View")
            .selected_text(format!("{:?}", post.view_mode))
            .show_ui(ui, |ui| {
                for mode in [
                    ViewMode::Color,
                    ViewMode::Depth,
                    ViewMode::Normals,
                    ViewMode::Edges,
                ] {
                    settings_changed |= ui
                        .selectable_value(&mut post.view_mode, mode, format!("{mode:?}"))
                        .changed();
                }
            });
        settings_changed |= ui.checkbox(&mut post.outline, "Outlines").changed();
        ui.label("Thickness:");
        settings_changed |= ui
            .add(egui::Slider::new(&mut post.outline_thickness, 0.5..=4.0))
            .changed();
        ui.label("Depth Threshold:");
        settings_changed |= ui
            .add(egui::Slider::new(&mut post.depth_threshold, 0.01..=1.0).logarithmic(true))
            .changed();
        ui.label("Normal Threshold:");
        settings_changed |= ui
            .add(egui::Slider::new(&mut post.normal_threshold, 0.05..=2.0).logarithmic(true))
            .changed();
        ui.label("Darken:");
        settings_changed |= ui
            .add(egui::Slider::new(&mut post.outline_darken, 0.0..=1.0))
            .changed();

        settings_changed |= ui.checkbox(&mut post.tonemap, "Tonemap").changed();
        ui.label("Exposure:");
        settings_changed |= ui
            .add(egui::Slider::new(&mut post.exposure, 0.1..=8.0).logarithmic(true))
            .changed();

        UiResult {
            actions,
            settings_changed,
        }
    }
}
