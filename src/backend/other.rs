//! Stubs for systems other than Windows. Every call fails with the same message.

use crate::catalog::Hive;
use anyhow::{Result, bail};

const MESSAGE: &str = "debloatx only works on windows";

pub fn read_dword(_hive: Hive, _key: &str, _name: &str) -> Result<Option<u32>> {
    bail!(MESSAGE)
}

pub fn write_dword(_hive: Hive, _key: &str, _name: &str, _value: u32) -> Result<()> {
    bail!(MESSAGE)
}

pub fn delete_value(_hive: Hive, _key: &str, _name: &str) -> Result<()> {
    bail!(MESSAGE)
}

pub fn app_installed(_package: &str) -> Result<bool> {
    bail!(MESSAGE)
}

pub fn installed_packages(_packages: &[&str]) -> Result<Vec<String>> {
    bail!(MESSAGE)
}

pub fn remove_app(_package: &str) -> Result<()> {
    bail!(MESSAGE)
}
