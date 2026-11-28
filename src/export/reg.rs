//! Writes and reads `.reg` files.
//!
//! regedit writes UTF-16LE with a byte order mark and CRLF line endings, so this
//! module does the same. That's the format Windows is most likely to accept without fuss.

use crate::catalog::{Action, Hive, Tweak};
use crate::journal::{Entry, Kind};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

const HEADER: &str = "Windows Registry Editor Version 5.00";

/// A `.reg` file that sets every tweak to its target value. Apps can't be removed
/// by a registry patch, so they're written as comments that point to `debloatx apply`.
pub fn preset_text(tweaks: &[&Tweak]) -> String {
    let mut out = Builder::new();
    for tweak in tweaks {
        match tweak.action {
            Action::Dword {
                hive,
                key,
                name,
                value,
            } => out.dword(hive, key, name, value),
            Action::RemoveApp { package } => out.note(&format!(
                "{} removes {package}, run `debloatx apply {}` to remove it",
                tweak.id, tweak.id
            )),
        }
    }
    out.finish()
}

/// A `.reg` file that puts back what the journal recorded, newest change first.
pub fn undo_text(entries: &[Entry]) -> String {
    let mut out = Builder::new();
    for entry in entries.iter().rev() {
        match &entry.kind {
            Kind::Dword {
                hive,
                key,
                name,
                previous,
            } => match previous {
                Some(value) => out.dword(*hive, key, name, *value),
                None => out.delete(*hive, key, name),
            },
            Kind::Removed { package } => {
                out.note(&format!("{package} must be reinstalled from the store"));
            }
        }
    }
    out.finish()
}

/// Writes the text as UTF-16LE with a byte order mark, the way regedit saves files.
pub fn write(path: &Path, text: &str) -> Result<()> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    fs::write(path, bytes).with_context(|| format!("failed to write {}", path.display()))
}

/// Reads a `.reg` file back as text. Accepts UTF-16LE with a byte order mark, and plain UTF-8.
pub fn read(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let (pairs, _) = rest.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
        return String::from_utf16(&units)
            .with_context(|| format!("{} is not valid utf-16", path.display()));
    }
    String::from_utf8(bytes).with_context(|| format!("{} is not valid utf-8", path.display()))
}

/// Builds the file one line at a time, opening a new `[key]` section only when the key changes.
struct Builder {
    lines: Vec<String>,
    section: Option<String>,
}

impl Builder {
    fn new() -> Self {
        Self {
            lines: vec![HEADER.to_string()],
            section: None,
        }
    }

    fn enter(&mut self, hive: Hive, key: &str) {
        let header = format!("[{}\\{key}]", hive.reg_name());
        if self.section.as_deref() != Some(header.as_str()) {
            self.lines.push(String::new());
            self.lines.push(header.clone());
            self.section = Some(header);
        }
    }

    fn dword(&mut self, hive: Hive, key: &str, name: &str, value: u32) {
        self.enter(hive, key);
        self.lines
            .push(format!("\"{}\"=dword:{value:08x}", escape(name)));
    }

    fn delete(&mut self, hive: Hive, key: &str, name: &str) {
        self.enter(hive, key);
        self.lines.push(format!("\"{}\"=-", escape(name)));
    }

    fn note(&mut self, text: &str) {
        self.lines.push(format!("; {text}"));
    }

    fn finish(self) -> String {
        let mut text = self.lines.join("\r\n");
        text.push_str("\r\n");
        text
    }
}

/// Value names in a `.reg` file escape backslashes and double quotes.
fn escape(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::preset::Preset;

    fn temp_file(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("debloatx-reg-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn preset_text_starts_with_header_and_uses_crlf() {
        let tweaks: Vec<&Tweak> = catalog::all()
            .filter(|t| Preset::Safe.includes(t))
            .collect();
        let text = preset_text(&tweaks);
        assert!(text.starts_with("Windows Registry Editor Version 5.00\r\n"));
        assert!(!text.replace("\r\n", "").contains('\n'));
    }

    #[test]
    fn preset_text_writes_dword_under_its_key() {
        let hidden = catalog::find("hidden_files").unwrap();
        let text = preset_text(&[hidden]);
        assert!(text.contains(
            "[HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced]"
        ));
        assert!(text.contains("\"Hidden\"=dword:00000001"));
    }

    #[test]
    fn apps_become_comments_not_registry_lines() {
        let news = catalog::find("bing_news").unwrap();
        let text = preset_text(&[news]);
        assert!(text.contains("; bing_news removes Microsoft.BingNews"));
        assert!(!text.contains("dword"));
    }

    #[test]
    fn undo_deletes_values_that_did_not_exist() {
        let entries = vec![Entry {
            id: "hidden_files".into(),
            kind: Kind::Dword {
                hive: Hive::CurrentUser,
                key: "Software\\Test".into(),
                name: "Hidden".into(),
                previous: None,
            },
        }];
        let text = undo_text(&entries);
        assert!(text.contains("\"Hidden\"=-"));
    }

    #[test]
    fn write_then_read_round_trips() {
        let path = temp_file("round_trip.reg");
        let text = "Windows Registry Editor Version 5.00\r\n\r\n; café\r\n";
        write(&path, text).unwrap();
        assert_eq!(read(&path).unwrap(), text);
        let _ = fs::remove_file(&path);
    }
}
