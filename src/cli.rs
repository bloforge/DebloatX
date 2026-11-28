//! Command-line arguments. The commands themselves live in `commands/`.

use crate::preset::Preset;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "debloatx",
    version,
    about = "Turn off Windows telemetry, ads, and bundled apps from the command line, with undo"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show every tweak, its level, and whether it's applied
    List {
        /// Print machine-readable JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Show what apply would change, without changing anything
    Plan {
        /// Which tweaks to consider
        #[arg(long, value_enum, default_value_t = Preset::Safe)]
        preset: Preset,
    },
    /// Apply pending tweaks, from the preset or only the ids you name
    Apply {
        ids: Vec<String>,
        /// Which tweaks to consider when no ids are given
        #[arg(long, value_enum, default_value_t = Preset::Safe)]
        preset: Preset,
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Revert every change recorded in the journal, newest first
    Undo {
        /// Skip the confirmation prompt
        #[arg(long)]
        yes: bool,
    },
    /// Write a .reg patch file, either the preset or the undo for the journal
    Export {
        /// Which tweaks the patch sets
        #[arg(long, value_enum, default_value_t = Preset::Safe)]
        preset: Preset,
        /// Write the undo patch for the journal instead of a preset
        #[arg(long)]
        undo: bool,
        /// Where to write the .reg file
        #[arg(long, default_value = "debloatx.reg")]
        out: PathBuf,
    },
}
