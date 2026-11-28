//! Turn off Windows telemetry, ads, and bundled apps, with undo.
//!
//! The binary in `main.rs` is a thin wrapper. Everything else lives here so it can be
//! tested and reused without going through the command line.

pub mod backend;
pub mod catalog;
pub mod cli;
pub mod commands;
pub mod engine;
pub mod export;
#[cfg(feature = "gui")]
pub mod gui;
pub mod i18n;
pub mod journal;
pub mod output;
pub mod preset;
pub mod settings;
