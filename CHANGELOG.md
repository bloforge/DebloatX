# Changelog

## Unreleased

### Features
- `list`, `plan`, `apply`, `undo`, and `export` commands
- `list --json` for scripts
- `safe` and `advanced` levels, with `--preset safe|all` on `plan`, `apply`, and `export`
- `.reg` patch files, written by `export` for a preset or for the journal's undo, with `patches/safe.reg` and `patches/all.reg` in the repo
- 22 tweaks across privacy, AI, Explorer and taskbar, and bundled apps. The full list is in `docs/tweaks.md`.
- Machine-wide diagnostic data setting, which needs an administrator terminal
- Undo journal in `%LOCALAPPDATA%\debloatx\journal.json`, with entries that record which registry hive they changed

- A desktop window, `debloatx-gui.exe`, behind the `gui` feature. It lists every tweak, asks before changing anything, runs apply and undo in the background, and can save a selection as a `.reg` patch.

### Changes
- The code is split into a library and a thin binary, with one file per catalog category and one per backend area

### Fixes
- Journals written before the hive field existed still load, and their entries are treated as current-user values
