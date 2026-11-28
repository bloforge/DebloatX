//! The desktop window. It uses the same catalog, engine, journal, and export code as the
//! command line, so the two behave the same way.

mod app;
mod fonts;
mod worker;

use anyhow::{Result, anyhow};
use eframe::egui;

/// Opens the window and blocks until it closes.
pub fn run() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("debloatx")
            .with_inner_size([980.0, 700.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "debloatx",
        options,
        Box::new(|cc| {
            fonts::install(&cc.egui_ctx);
            Ok(Box::new(app::DebloatxApp::new()))
        }),
    )
    .map_err(|err| anyhow!("failed to open the window: {err}"))
}
