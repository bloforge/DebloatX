//! Store apps for the current user, managed through the Appx PowerShell cmdlets.

use anyhow::{Context, Result, bail};
use std::os::windows::process::CommandExt;
use std::process::{Command, Output};

/// Keeps PowerShell from opening a console window. The window app starts it in the background,
/// and without this flag every call would flash a command prompt.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn powershell(script: &str) -> Result<Output> {
    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .context("failed to start powershell")
}

pub fn app_installed(package: &str) -> Result<bool> {
    let installed = installed_packages(&[package])?;
    Ok(installed.iter().any(|name| name == package))
}

/// Which of `packages` are installed. One PowerShell call covers all of them, because
/// starting PowerShell takes about a second each time.
pub fn installed_packages(packages: &[&str]) -> Result<Vec<String>> {
    if packages.is_empty() {
        return Ok(Vec::new());
    }
    // -Name takes one string, so list the installed packages and filter them in PowerShell.
    let names = packages
        .iter()
        .map(|package| format!("'{package}'"))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$wanted = @({names}); Get-AppxPackage | Where-Object {{ $wanted -contains $_.Name }} | Select-Object -ExpandProperty Name"
    );
    let out = powershell(&script)?;
    if !out.status.success() {
        bail!("failed to query installed apps");
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect())
}

pub fn remove_app(package: &str) -> Result<()> {
    let script = format!("Get-AppxPackage -Name {package} | Remove-AppxPackage");
    let out = powershell(&script)?;
    if !out.status.success() {
        bail!(
            "failed to remove {package}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}
