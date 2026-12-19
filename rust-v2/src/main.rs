mod app;
mod config;
mod diagnostics;
pub mod input;
pub mod controller;

use anyhow::Context;
use eframe::NativeOptions;
use tracing::info;

fn main() -> anyhow::Result<()> {
    diagnostics::initialize()?;

    let config =
        config::ConfigStore::load_default().context("failed to load application configuration")?;

    info!(
        config_path = %config.path().display(),
        "starting XboxControllerHotkey Rust development build"
    );

    let options = NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("XboxControllerHotkey")
            .with_inner_size([460.0, 560.0])
            .with_min_inner_size([400.0, 460.0]),
        ..Default::default()
    };

    eframe::run_native(
        "XboxControllerHotkey",
        options,
        Box::new(move |_creation_context| Ok(Box::new(app::XboxControllerHotkeyApp::new(config)))),
    )
    .map_err(|error| anyhow::anyhow!("UI runtime failed: {error}"))
}
