//! Fonts for the window. egui's built-in font covers Latin text. Cyrillic and Chinese need a
//! system font, so we add Windows' own fonts as fallbacks. If a file is missing, the window
//! still opens and those letters show as boxes.

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

const FALLBACKS: &[(&str, &str)] = &[
    // Segoe UI covers Latin and Cyrillic.
    ("segoe-ui", "C:/Windows/Fonts/segoeui.ttf"),
    // Microsoft YaHei covers Chinese.
    ("yahei", "C:/Windows/Fonts/msyh.ttc"),
];

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, path) in FALLBACKS {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        fonts
            .font_data
            .insert((*name).to_string(), Arc::new(FontData::from_owned(bytes)));
        // Added at the end of each family, so egui's own font is still used first.
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push((*name).to_string());
        }
    }
    ctx.set_fonts(fonts);
}
