use crate::engine;
use crate::output;
use crate::preset::Preset;
use anyhow::Result;

pub fn run(preset: Preset) -> Result<()> {
    let todo = engine::pending(&[], preset)?;
    if todo.is_empty() {
        println!("nothing to change");
        return Ok(());
    }
    output::print_changes(&todo);
    Ok(())
}
