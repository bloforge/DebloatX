# Changelog

## Unreleased

## 0.1.1 - 2026-11-28

### Window
- A star banner at the top of the window, with a link to the repository, translated into all eight languages

### Packaging
- Dockerfile that builds the portable code on Linux and runs its tests
- Chocolatey package: an XML `.nuspec` and a PowerShell install script

### Project
- Browser test in TypeScript, run by Node without a build step
- `tools/check_versions.py` fails when the version differs between Cargo.toml, the package files, and the changelog
- `tools/release_notes.py` puts the changelog section for a version into the draft release
- PowerShell scripts are parsed by the Windows check, so a syntax error fails CI

## 0.1.0 - 2026-11-28

First release.

### Window
- `debloatx-gui.exe`: lists every tweak by category, asks before changing anything, and runs apply and undo in the background so the window keeps responding
- Interface in eight languages: English, Deutsch, Español, Français, Italiano, Português (Brasil), Русский, and 简体中文. It follows the system language on first start, and the choice is remembered.
- About window with the version, license, source link, a link to help with translations, and a note that debloatx isn't affiliated with Microsoft
- Save the ticked tweaks as a `.reg` patch file to review or import later
- Machine-wide settings are marked and need the window to run as administrator

### Command line
- `list`, `plan`, `apply`, `undo`, and `export` commands. Output stays in English, so scripts get the same text on every machine.
- `list --json` for scripts
- `--preset safe|all` on `plan`, `apply`, and `export`
- `export` writes a `.reg` patch for a preset, or the undo for the journal with `--undo`

### Tweaks
- 20 tweaks across privacy, Copilot, File Explorer and the taskbar, and bundled apps. The full list is in `docs/tweaks.md`.
- Each tweak is marked `safe` or `advanced`. Only safe tweaks are selected by default.
- Bundled apps can be removed. Removal can't be undone from the tool, so reinstall from the Microsoft Store.

### Safety
- Undo journal in `%LOCALAPPDATA%\debloatx\journal.json`, with the value each change replaced. It's saved after every change, so an interrupted run can still be undone.
- Patch files in `patches/` are checked against the catalog by the test suite.

### Project
- Library and two binaries, with one file per catalog category and per backend area
- CI on Windows and Ubuntu, and a release workflow that opens a draft release from a version tag
- Documentation in `docs/`: tweaks, architecture, patch files, journal format, and the window

### Fixes
- Journals written before the machine-wide setting existed still load, and their entries are treated as current-user values
- The window no longer opens console windows, and it no longer freezes while it reads settings or applies changes
