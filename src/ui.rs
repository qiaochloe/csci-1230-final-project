use crate::settings::Settings;

// Action requested by the sidebar UI that needs resources
pub enum UiAction {
    UploadFile,
    SaveImage,
    // Render the current scene from the current viewpoint with the ray tracer
    #[cfg(feature = "raytracer")]
    Raytrace,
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

        #[cfg(feature = "raytracer")]
        {
            ui.heading("Raytracer");
            if ui.button("Render").clicked() {
                actions.push(UiAction::Raytrace);
            }
            ui.horizontal(|ui| {
                ui.label("Width:");
                ui.add(egui::DragValue::new(&mut settings.rt_width).range(64..=4096));
                ui.label("Height:");
                ui.add(egui::DragValue::new(&mut settings.rt_height).range(64..=4096));
            });
            ui.checkbox(&mut settings.rt_shadows, "Shadows");
            ui.checkbox(&mut settings.rt_reflect, "Reflections");
            ui.checkbox(&mut settings.rt_refract, "Refraction");
            ui.checkbox(&mut settings.rt_texture, "Textures");
            ui.checkbox(&mut settings.rt_super_sample, "Supersampling");
            if settings.rt_super_sample {
                ui.label("Samples per Pixel:");
                ui.add(egui::Slider::new(&mut settings.rt_samples_per_pixel, 1..=64));
            }
            ui.label("Max Recursive Depth:");
            ui.add(egui::Slider::new(&mut settings.rt_max_depth, 0..=10));
        }

        ui.heading("Extra Credit");
        settings_changed |= ui
            .checkbox(&mut settings.extra_credit1, "Extra Credit 1")
            .changed();
        settings_changed |= ui
            .checkbox(&mut settings.extra_credit2, "Extra Credit 2")
            .changed();
        settings_changed |= ui
            .checkbox(&mut settings.extra_credit3, "Extra Credit 3")
            .changed();
        settings_changed |= ui
            .checkbox(&mut settings.extra_credit4, "Extra Credit 4")
            .changed();

        UiResult {
            actions,
            settings_changed,
        }
    }
}
