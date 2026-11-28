//! Every tweak id must appear in `docs/tweaks.md`, so the docs can't quietly fall behind the catalog.

use debloatx::catalog;
use std::fs;
use std::path::Path;

#[test]
fn every_tweak_is_documented() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/tweaks.md");
    let text = fs::read_to_string(&path).expect("docs/tweaks.md is missing");
    for tweak in catalog::all() {
        assert!(
            text.contains(&format!("`{}`", tweak.id)),
            "docs/tweaks.md does not mention `{}`",
            tweak.id
        );
    }
}
