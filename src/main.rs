//! Command-line entry point. Parsing and dispatch only, so the logic stays in the library.

use anyhow::Result;
use clap::Parser;
use debloatx::cli::{Cli, Command};
use debloatx::{commands, journal};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let journal_path = journal::default_path();
    match cli.command {
        Command::List { json } => commands::list::run(json),
        Command::Plan { preset } => commands::plan::run(preset),
        Command::Apply { ids, preset, yes } => {
            commands::apply::run(&ids, preset, yes, &journal_path)
        }
        Command::Undo { yes } => commands::undo::run(yes, &journal_path),
        Command::Export { preset, undo, out } => {
            commands::export::run(preset, undo, &out, &journal_path)
        }
    }
}
