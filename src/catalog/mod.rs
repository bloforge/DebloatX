//! The tweak catalog. Each category lives in its own file, and this module
//! stitches them together in the order they're listed.

mod ai;
mod apps;
mod keys;
mod privacy;
mod types;
mod ui;

pub use types::{Action, Category, Hive, Level, Tweak};

pub fn all() -> impl Iterator<Item = &'static Tweak> {
    privacy::TWEAKS
        .iter()
        .chain(ai::TWEAKS)
        .chain(ui::TWEAKS)
        .chain(apps::TWEAKS)
}

pub fn find(id: &str) -> Option<&'static Tweak> {
    all().find(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique() {
        let mut seen = HashSet::new();
        for t in all() {
            assert!(seen.insert(t.id), "duplicate tweak id {}", t.id);
        }
    }

    #[test]
    fn titles_have_no_trailing_period() {
        for t in all() {
            assert!(!t.title.ends_with('.'), "{} ends with a period", t.id);
        }
    }

    #[test]
    fn safe_tweaks_never_need_admin() {
        for t in all().filter(|t| t.level == Level::Safe) {
            assert!(!t.needs_admin(), "{} is safe but needs admin", t.id);
        }
    }

    #[test]
    fn admin_tweaks_are_advanced() {
        for t in all().filter(|t| t.needs_admin()) {
            assert_eq!(t.level, Level::Advanced, "{} needs admin but is safe", t.id);
        }
    }

    #[test]
    fn find_returns_known_ids_only() {
        assert!(find("hidden_files").is_some());
        assert!(find("no_such_tweak").is_none());
    }
}
