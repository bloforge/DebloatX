//! Everything that prints to the terminal, so commands stay about the work.

use crate::catalog::{Action, Tweak};
use anyhow::Result;
use std::io::{self, Write};

/// One line per change, with what it means for undo.
pub fn print_changes(tweaks: &[&Tweak]) {
    for tweak in tweaks {
        let note = match tweak.action {
            Action::Dword { .. } if tweak.needs_admin() => "reversible, needs admin",
            Action::Dword { .. } => "reversible",
            Action::RemoveApp { .. } => "reinstall from the store to undo",
        };
        println!("  {:<22} {} ({note})", tweak.id, tweak.title);
    }
}

/// Asks a yes or no question. Anything other than `y` or `yes` counts as no.
pub fn confirm(question: &str) -> Result<bool> {
    print!("{question} [y/N] ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}
