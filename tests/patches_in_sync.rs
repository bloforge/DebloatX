//! The `.reg` files in `patches/` must match what the catalog generates today.
//! If this fails, regenerate them with the commands in `patches/README.md`.

use debloatx::catalog;
use debloatx::export::reg;
use debloatx::preset::Preset;
use std::path::Path;

fn project_file(relative: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn expected(preset: Preset) -> String {
    let tweaks: Vec<_> = catalog::all().filter(|t| preset.includes(t)).collect();
    reg::preset_text(&tweaks)
}

#[test]
fn safe_patch_matches_catalog() {
    let actual = reg::read(&project_file("patches/safe.reg"))
        .expect("patches/safe.reg is missing, see patches/README.md");
    assert_eq!(
        actual,
        expected(Preset::Safe),
        "patches/safe.reg is stale, see patches/README.md"
    );
}

#[test]
fn all_patch_matches_catalog() {
    let actual = reg::read(&project_file("patches/all.reg"))
        .expect("patches/all.reg is missing, see patches/README.md");
    assert_eq!(
        actual,
        expected(Preset::All),
        "patches/all.reg is stale, see patches/README.md"
    );
}
