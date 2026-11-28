//! Settings the window remembers between runs, such as the chosen language.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// A language code such as `de-DE`. None means use the system language.
    #[serde(default)]
    pub language: Option<String>,
}

/// `%LOCALAPPDATA%\debloatx\settings.json`, next to the journal.
pub fn default_path() -> PathBuf {
    crate::journal::default_path().with_file_name("settings.json")
}

/// Reads the settings. A missing or unreadable file gives the defaults, so a bad file never
/// stops the window from opening.
pub fn load(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: &Settings) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("failed to create {}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(settings).context("failed to encode settings")?;
    fs::write(path, text).with_context(|| format!("failed to write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("debloatx-settings-{}", std::process::id()));
        dir.join(name)
    }

    #[test]
    fn missing_file_gives_defaults() {
        let path = temp_file("missing-settings.json");
        let _ = fs::remove_file(&path);
        assert_eq!(load(&path), Settings::default());
    }

    #[test]
    fn broken_file_gives_defaults() {
        let path = temp_file("broken-settings.json");
        save(&path, &Settings::default()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(load(&path), Settings::default());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn language_round_trips() {
        let path = temp_file("round-trip-settings.json");
        let settings = Settings {
            language: Some("de-DE".to_string()),
        };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), settings);
        let _ = fs::remove_file(&path);
    }
}
