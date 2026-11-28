//! Decides what needs changing, and applies or reverts one tweak at a time.
//! Nothing here prints. Commands decide how to show results.

use crate::backend;
use crate::catalog::{self, Action, Tweak};
use crate::journal::{Entry, Kind};
use crate::preset::Preset;
use anyhow::{Result, anyhow};

pub fn is_applied(tweak: &Tweak) -> Result<bool> {
    match tweak.action {
        Action::Dword {
            hive,
            key,
            name,
            value,
        } => Ok(backend::read_dword(hive, key, name)? == Some(value)),
        Action::RemoveApp { package } => Ok(!backend::app_installed(package)?),
    }
}

/// Reads many tweaks at once. All the Store apps are checked with one PowerShell call,
/// so reading the whole list takes a second or two rather than a second per app.
pub fn read_states(tweaks: &[&Tweak]) -> Vec<Result<bool>> {
    let packages: Vec<&str> = tweaks
        .iter()
        .filter_map(|tweak| match tweak.action {
            Action::RemoveApp { package } => Some(package),
            Action::Dword { .. } => None,
        })
        .collect();
    let installed = backend::installed_packages(&packages).map_err(|err| format!("{err:#}"));
    tweaks
        .iter()
        .map(|tweak| match tweak.action {
            Action::Dword { .. } => is_applied(tweak),
            Action::RemoveApp { package } => match &installed {
                Ok(names) => Ok(!names.iter().any(|name| name == package)),
                Err(err) => Err(anyhow!("{err}")),
            },
        })
        .collect()
}

/// The tweaks a command is about. Named ids win over the preset.
pub fn select(ids: &[String], preset: Preset) -> Result<Vec<&'static Tweak>> {
    if ids.is_empty() {
        return Ok(catalog::all().filter(|t| preset.includes(t)).collect());
    }
    ids.iter()
        .map(|id| {
            catalog::find(id)
                .ok_or_else(|| anyhow!("unknown tweak {id}, run `debloatx list` to see the ids"))
        })
        .collect()
}

/// The selected tweaks that aren't applied yet.
pub fn pending(ids: &[String], preset: Preset) -> Result<Vec<&'static Tweak>> {
    let selected = select(ids, preset)?;
    let states = read_states(&selected);
    let mut out = Vec::new();
    for (tweak, state) in selected.into_iter().zip(states) {
        if !state? {
            out.push(tweak);
        }
    }
    Ok(out)
}

/// Applies one tweak and returns the journal entry that undoes it.
pub fn apply_one(tweak: &Tweak) -> Result<Entry> {
    let kind = match tweak.action {
        Action::Dword {
            hive,
            key,
            name,
            value,
        } => {
            let previous = backend::read_dword(hive, key, name)?;
            backend::write_dword(hive, key, name, value)?;
            Kind::Dword {
                hive,
                key: key.to_string(),
                name: name.to_string(),
                previous,
            }
        }
        Action::RemoveApp { package } => {
            backend::remove_app(package)?;
            Kind::Removed {
                package: package.to_string(),
            }
        }
    };
    Ok(Entry {
        id: tweak.id.to_string(),
        kind,
    })
}

/// Reverts one journal entry. Returns a note when the change can't be restored
/// from here, such as a removed app that has to be reinstalled.
pub fn revert_one(entry: &Entry) -> Result<Option<String>> {
    match &entry.kind {
        Kind::Dword {
            hive,
            key,
            name,
            previous,
        } => {
            match previous {
                Some(value) => backend::write_dword(*hive, key, name, *value)?,
                None => backend::delete_value(*hive, key, name)?,
            }
            Ok(None)
        }
        Kind::Removed { package } => Ok(Some(format!(
            "{package} can't be restored here, reinstall it from the store"
        ))),
    }
}
