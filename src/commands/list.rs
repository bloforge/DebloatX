use crate::catalog::{self, Tweak};
use crate::engine;
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct Row {
    id: &'static str,
    category: &'static str,
    level: &'static str,
    needs_admin: bool,
    applied: bool,
    title: &'static str,
}

pub fn run(json: bool) -> Result<()> {
    let tweaks: Vec<&Tweak> = catalog::all().collect();
    let states = engine::read_states(&tweaks);
    let mut rows = Vec::new();
    for (tweak, state) in tweaks.into_iter().zip(states) {
        rows.push(Row {
            id: tweak.id,
            category: tweak.category.label(),
            level: tweak.level.label(),
            needs_admin: tweak.needs_admin(),
            applied: state?,
            title: tweak.title,
        });
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }
    for row in &rows {
        let state = if row.applied { "applied" } else { "pending" };
        let admin = if row.needs_admin { " admin" } else { "" };
        println!(
            "{:<22} {:<8} {:<9} {:<8}{} {}",
            row.id, row.category, row.level, state, admin, row.title
        );
    }
    Ok(())
}
