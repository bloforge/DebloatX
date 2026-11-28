use crate::engine;
use crate::journal::Journal;
use crate::output;
use crate::preset::Preset;
use anyhow::Result;
use std::path::Path;

pub fn run(ids: &[String], preset: Preset, yes: bool, journal_path: &Path) -> Result<()> {
    let todo = engine::pending(ids, preset)?;
    if todo.is_empty() {
        println!("nothing to apply");
        return Ok(());
    }
    output::print_changes(&todo);
    if !yes && !output::confirm("apply these changes?")? {
        println!("cancelled");
        return Ok(());
    }

    let mut journal = Journal::load(journal_path)?;
    for tweak in todo {
        let entry = engine::apply_one(tweak)?;
        journal.entries.push(entry);
        // Save after each tweak, so a failure partway through is still undoable.
        journal.save(journal_path)?;
        println!("applied {}", tweak.id);
    }
    Ok(())
}
