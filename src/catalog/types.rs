//! The shapes every tweak is built from.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Privacy,
    Ai,
    Ui,
    Apps,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Category::Privacy => "privacy",
            Category::Ai => "ai",
            Category::Ui => "ui",
            Category::Apps => "apps",
        }
    }
}

/// `Safe` tweaks don't change how Windows behaves day to day. `Advanced` ones can
/// remove something a person might use, or need an administrator terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Safe,
    Advanced,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::Safe => "safe",
            Level::Advanced => "advanced",
        }
    }
}

/// Which registry root a value lives under. Machine-wide values need an elevated terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Hive {
    #[default]
    CurrentUser,
    LocalMachine,
}

impl Hive {
    /// The root name regedit uses, as written at the start of a `.reg` section.
    pub fn reg_name(self) -> &'static str {
        match self {
            Hive::CurrentUser => "HKEY_CURRENT_USER",
            Hive::LocalMachine => "HKEY_LOCAL_MACHINE",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Set a DWORD value under the given hive.
    Dword {
        hive: Hive,
        key: &'static str,
        name: &'static str,
        value: u32,
    },
    /// Remove a Store app for the current user. Reverting needs a reinstall from the Store.
    RemoveApp { package: &'static str },
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Tweak {
    pub id: &'static str,
    pub category: Category,
    pub level: Level,
    pub title: &'static str,
    pub action: Action,
}

impl Tweak {
    pub fn needs_admin(&self) -> bool {
        matches!(
            self.action,
            Action::Dword {
                hive: Hive::LocalMachine,
                ..
            }
        )
    }
}
