//! Desktop window entry point. Release builds open without a console window.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    if let Err(err) = debloatx::gui::run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}
