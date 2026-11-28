//! Which tweaks a command looks at when no ids are named.

use crate::catalog::{Level, Tweak};
use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Preset {
    /// Only tweaks that don't change everyday behavior
    Safe,
    /// Every tweak, including advanced ones and machine-wide settings
    All,
}

impl Preset {
    pub fn includes(self, tweak: &Tweak) -> bool {
        match self {
            Preset::Safe => tweak.level == Level::Safe,
            Preset::All => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    #[test]
    fn safe_is_a_subset_of_all() {
        for t in catalog::all() {
            if Preset::Safe.includes(t) {
                assert!(Preset::All.includes(t));
            }
        }
    }

    #[test]
    fn safe_leaves_out_advanced_tweaks() {
        for t in catalog::all().filter(|t| t.level == Level::Advanced) {
            assert!(!Preset::Safe.includes(t), "{} should not be in safe", t.id);
        }
    }
}
