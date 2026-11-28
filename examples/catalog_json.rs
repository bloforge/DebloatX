//! Prints the whole tweak catalog as JSON. The web page in `site/` reads this file to build
//! its `.reg` patch, so the page and the program always use the same data.
//!
//! Run it with `cargo run --example catalog_json > site/data/catalog.json`.

use debloatx::catalog;

fn main() -> anyhow::Result<()> {
    let tweaks: Vec<_> = catalog::all().collect();
    println!("{}", serde_json::to_string_pretty(&tweaks)?);
    Ok(())
}
