//! Prints the tweak catalog without reading the registry.
//!
//! Run it with `cargo run --example list_catalog`.

use debloatx::catalog;

fn main() {
    for tweak in catalog::all() {
        println!(
            "{:<22} {:<8} {:<9} {}",
            tweak.id,
            tweak.category.label(),
            tweak.level.label(),
            tweak.title
        );
    }
}
