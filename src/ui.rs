use crate::settings::Settings;

// Action requested by the sidebar UI that needs resources (the GL context,
// the window) the UI panel itself doesn't own. The caller (main.rs) performs
// the actual work, mirroring how MainWindow::onUploadFile / onSaveImage call
// into `realtime` in the C++ stencil.
pub enum UiAction {
    UploadFile,
    SaveImage,
}

// Everything the UI pass produced this frame: file actions to perform, and
// whether any widget changed a value (mirrors the C++ stencil calling
// `realtime->settingsChanged()` from every on*Changed slot).
pub struct UiResult {
    pub actions: Vec<UiAction>,
    pub settings_changed: bool,
}

// Mirrors MainWindow from mainwindow.h/.cpp: owns the sidebar widget state
// and keeps `settings` in sync as the user drags sliders / toggles checkboxes.
pub struct MainWindow {
    p1_value: i32,
    p2_value: i32,
    near_value: f64,
    far_value: f64,
}

impl MainWindow {
    pub fn new() -> Self {
        let mut window = MainWindow {
            p1_value: 1,
            p2_value: 1,
            near_value: 1.0,
            far_value: 1.0,
        };

        // Set default values of 5 for tesselation parameters
        window.p1_value = 5;
        window.p2_value = 5;

        // Set default values for near and far planes
        window.near_value = 0.1;
        window.far_value = 10.0;

        window
    }

    // Applies the current widget state onto `settings` the way initialize()
    // does in the C++ stencil, before the first settingsChanged() fires.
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
