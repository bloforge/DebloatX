use crate::engine;
use crate::journal::Journal;
use crate::output;
use anyhow::Result;
use std::path::Path;

pub fn run(yes: bool, journal_path: &Path) -> Result<()> {
    let mut journal = Journal::load(journal_path)?;
    if journal.entries.is_empty() {
        println!("nothing to undo");
        return Ok(());
    }
    for entry in journal.entries.iter().rev() {
        println!("  {}", entry.id);
    }
    if !yes && !output::confirm("revert these changes?")? {
        println!("cancelled");
        return Ok(());
    }

    while let Some(entry) = journal.entries.pop() {
        if let Some(note) = engine::revert_one(&entry)? {
            println!("{note}");
        }
        journal.save(journal_path)?;
        println!("reverted {}", entry.id);
    }
    Ok(())
}
