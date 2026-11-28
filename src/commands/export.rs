use crate::catalog::{self, Tweak};
use crate::export::reg;
use crate::journal::Journal;
use crate::preset::Preset;
use anyhow::Result;
use std::path::Path;

/// Writes a `.reg` patch. With `undo`, it restores what the journal recorded,
/// and the preset is ignored.
pub fn run(preset: Preset, undo: bool, out: &Path, journal_path: &Path) -> Result<()> {
    let text = if undo {
        let journal = Journal::load(journal_path)?;
        reg::undo_text(&journal.entries)
    } else {
        let tweaks: Vec<&Tweak> = catalog::all().filter(|t| preset.includes(t)).collect();
        reg::preset_text(&tweaks)
    };
    reg::write(out, &text)?;
    println!("wrote {}", out.display());
    Ok(())
}
