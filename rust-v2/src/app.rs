use eframe::egui;

use crate::{
    config::ConfigStore,
    service::{ControllerService, ServiceEvent},
};

pub struct XboxControllerHotkeyApp {
    config: ConfigStore,
    controller_service: ControllerService,
    controller_status: String,
    last_action: String,
}

impl XboxControllerHotkeyApp {
    pub fn new(config: ConfigStore) -> Self {
        let controller_service =
            ControllerService::start(config.config().shortcut_controls.clone());
        Self {
            config,
            controller_service,
            controller_status: "Looking for an Xbox controller…".into(),
            last_action: "Waiting for controller input".into(),
        }
    }
}

impl eframe::App for XboxControllerHotkeyApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        while let Some(event) = self.controller_service.try_event() {
            match event {
                ServiceEvent::Connected(slot) => {
                    self.controller_status =
                        format!("Xbox controller connected (slot {})", slot + 1);
                }
                ServiceEvent::Disconnected => {
                    self.controller_status = "No Xbox controller detected".into();
                }
                ServiceEvent::CaptureTriggered => {
                    self.last_action = "Sent Win + Alt + G to Xbox Game Bar".into();
                }
                ServiceEvent::Error(error) => {
                    self.controller_status = format!("Controller service error: {error}");
                }
            }
        }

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
                    ui.label(&self.controller_status);
                    ui.label("Native XInput polling active at approximately 125 Hz.");
                });

                ui.add_space(16.0);
                ui.heading("Record That shortcut");
                ui.label(
                    self.config
                        .config()
                        .shortcut_controls
                        .iter()
                        .map(|control| control.to_uppercase())
                        .collect::<Vec<_>>()
                        .join(" + "),
                );
                ui.label(&self.last_action);

                ui.add_space(20.0);
                ui.weak(
                    "Capture dispatch is active. Clip-file verification is not implemented yet.",
                );
                ui.weak("This build runs independently of the existing Python V2 installation.");
            });
        });

        context.request_repaint_after(std::time::Duration::from_millis(100));
    }
}
