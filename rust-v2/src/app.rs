use eframe::egui;

use crate::config::ConfigStore;

pub struct XboxControllerHotkeyApp {
    config: ConfigStore,
}

impl XboxControllerHotkeyApp {
    pub fn new(config: ConfigStore) -> Self {
        Self { config }
    }
}

impl eframe::App for XboxControllerHotkeyApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.heading("XboxControllerHotkey");
                ui.label("Rust development build");
                ui.add_space(24.0);

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.heading("Controller status");
                    ui.add_space(8.0);
                    ui.label("Shortcut state machine implemented and covered by tests.");
                    ui.label("Hardware controller polling is the next milestone.");
                });

                ui.add_space(16.0);
                ui.heading("Shortcut");
                ui.label(
                    self.config
                        .config()
                        .shortcut_controls
                        .iter()
                        .map(|control| control.to_uppercase())
                        .collect::<Vec<_>>()
                        .join(" + "),
                );

                ui.add_space(20.0);
                ui.weak("This build runs independently of the existing Python V2 installation.");
            });
        });
    }
}
