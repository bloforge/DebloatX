//! The undo journal. Each applied change is written here before the next one runs,
//! so a failure partway through can still be undone.

mod entry;

pub use entry::{Entry, Kind};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Journal {
    pub entries: Vec<Entry>,
}

/// `%LOCALAPPDATA%\debloatx\journal.json`, or the current folder if that isn't set.
pub fn default_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("debloatx").join("journal.json")
}

impl Journal {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)
                .with_context(|| format!("failed to create {}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).context("failed to encode journal")?;
        fs::write(path, text).with_context(|| format!("failed to write {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Hive;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("debloatx-test-{}", std::process::id()));
        dir.join(name)
    }

    #[test]
    fn missing_file_loads_empty() {
        let path = temp_file("missing.json");
        let _ = fs::remove_file(&path);
        assert_eq!(Journal::load(&path).unwrap(), Journal::default());
    }

    #[test]
    fn old_journal_without_hive_loads_as_current_user() {
        let old = r#"{"entries":[{"id":"hidden_files","kind":{"kind":"dword","key":"K","name":"Hidden","previous":0}}]}"#;
        let journal: Journal = serde_json::from_str(old).unwrap();
        match &journal.entries[0].kind {
            Kind::Dword { hive, .. } => assert_eq!(*hive, Hive::CurrentUser),
            other => panic!("unexpected kind {other:?}"),
        }
    }

    #[test]
    fn round_trip_keeps_entries() {
        let path = temp_file("round_trip.json");
        let journal = Journal {
            entries: vec![
                Entry {
                    id: "telemetry_policy".into(),
                    kind: Kind::Dword {
                        hive: Hive::LocalMachine,
                        key: "SOFTWARE\\Test".into(),
                        name: "AllowTelemetry".into(),
                        previous: Some(1),
                    },
                },
                Entry {
                    id: "bing_news".into(),
                    kind: Kind::Removed {
                        package: "Microsoft.BingNews".into(),
                    },
                },
            ],
        };
        journal.save(&path).unwrap();
        assert_eq!(Journal::load(&path).unwrap(), journal);
        let _ = fs::remove_file(&path);
    }
}
