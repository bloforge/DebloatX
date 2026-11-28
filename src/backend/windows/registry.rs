//! DWORD values under HKEY_CURRENT_USER or HKEY_LOCAL_MACHINE.
//! Current-user values need no admin rights. Machine-wide writes do.

use crate::catalog::Hive;
use anyhow::{Context, Result, anyhow};
use std::io::ErrorKind;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};

fn root(hive: Hive) -> RegKey {
    match hive {
        Hive::CurrentUser => RegKey::predef(HKEY_CURRENT_USER),
        Hive::LocalMachine => RegKey::predef(HKEY_LOCAL_MACHINE),
    }
}

pub fn read_dword(hive: Hive, key: &str, name: &str) -> Result<Option<u32>> {
    let sub = match root(hive).open_subkey_with_flags(key, KEY_READ) {
        Ok(sub) => sub,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("failed to open {key}")),
    };
    match sub.get_value::<u32, _>(name) {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("failed to read {name}")),
    }
}

pub fn write_dword(hive: Hive, key: &str, name: &str, value: u32) -> Result<()> {
    let (sub, _) = root(hive)
        .create_subkey_with_flags(key, KEY_READ | KEY_WRITE)
        .map_err(|e| denied(e, key))?;
    sub.set_value(name, &value).map_err(|e| denied(e, name))
}

pub fn delete_value(hive: Hive, key: &str, name: &str) -> Result<()> {
    let sub = match root(hive).open_subkey_with_flags(key, KEY_WRITE) {
        Ok(sub) => sub,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(denied(e, key)),
    };
    match sub.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(denied(e, name)),
    }
}

/// Turns a permission error into a message that tells the user what to do.
fn denied(err: std::io::Error, what: &str) -> anyhow::Error {
    if err.kind() == ErrorKind::PermissionDenied {
        anyhow!("access denied for {what}, run debloatx from an elevated terminal")
    } else {
        anyhow::Error::from(err).context(format!("failed to write {what}"))
    }
}
