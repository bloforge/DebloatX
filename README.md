# debloatx

**Turn off Windows telemetry, ads, and bundled apps. Every change can be undone.**

[![Latest release](https://img.shields.io/github/v/release/bloforge/debloatx?label=latest%20release)](https://github.com/bloforge/debloatx/releases/latest)
[![CI](https://github.com/bloforge/debloatx/actions/workflows/ci.yml/badge.svg)](https://github.com/bloforge/debloatx/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

![The debloatx window](assets/window.png)

debloatx is a Windows program with a window and a command line. You tick the changes you want, read the list, and press apply. Every change is written to a journal first, so **undo everything** puts the old values back. Nothing happens until you confirm.

![Apply and undo from the window](assets/demo.gif)

## Get started

1. Open the [latest release](https://github.com/bloforge/debloatx/releases/latest) and download `debloatx-<version>-windows-x64.zip`.
2. Check the download against `SHA256SUMS.txt` (see [Verify your download](#verify-your-download)).
3. Unzip it and run `debloatx-gui.exe`.
4. Read the list. The safe tweaks are already ticked. Press **apply** and confirm.

Most tweaks work as a normal user. Machine-wide settings need an administrator terminal, which you can open by searching for *terminal* in the Start menu, right-clicking it, and choosing *Run as administrator*. The window tells you which tweaks need that.

## Features

- **Tweaks by category.** Privacy, Copilot, File Explorer and the taskbar, and bundled apps. The full list is in [docs/tweaks.md](docs/tweaks.md).
- **Safe and advanced.** Safe tweaks don't change how Windows behaves day to day. Advanced tweaks can remove something you might use, so they're hidden until you turn them on.
- **Undo.** Each reversible change records the value it replaced. Undo restores them, newest first.
- **Patch files.** Save your selection as a `.reg` file, read every line, and import it yourself. See [docs/patches.md](docs/patches.md).
- **Eight languages.** English, Deutsch, Español, Français, Italiano, Português (Brasil), Русский, and 简体中文. Pick one in the window. It follows your system language on first start.
- **No background service.** It runs when you open it and exits when you close it.
- **Command line.** The same work from a terminal, for scripts. Output is always English. See [Command line](#command-line).

## What it changes, and what it doesn't

Almost every change is per-user (`HKEY_CURRENT_USER`), so it doesn't need administrator rights. The one exception is the advanced telemetry setting, which is machine-wide.

It does **not** touch drivers, services, Windows Update, Microsoft Defender, or the firewall.

Removed apps can be installed again from the Microsoft Store. Their removal can't be undone from the tool.

## Languages

| Language | Code | Translated by |
| --- | --- | --- |
| English | `en-US` | the project |
| Deutsch | `de-DE` | draft, needs review |
| Español | `es-ES` | draft, needs review |
| Français | `fr-FR` | draft, needs review |
| Italiano | `it-IT` | draft, needs review |
| Português (Brasil) | `pt-BR` | draft, needs review |
| Русский | `ru-RU` | draft, needs review |
| 简体中文 | `zh-CN` | draft, needs review |

The translations are drafts. If a line reads wrong, open an issue or a pull request. Each language is one file in [`locales/`](locales), and a test fails if a language is missing a line. To add a language, copy `en-US.json`, translate the values, and add it to the list in `src/i18n/mod.rs`.

## Verify your download

Each release has a `SHA256SUMS.txt` file. In PowerShell, in the folder where you saved the zip:

```powershell
(Get-FileHash .\debloatx-0.1.0-windows-x64.zip -Algorithm SHA256).Hash.ToLower()
Get-Content .\SHA256SUMS.txt
```

The two hashes must match. If they don't, don't run the program, and open an issue.

## Command line

```powershell
debloatx list                       # every tweak, its level, and whether it's applied
debloatx list --json                # the same, as JSON for scripts
debloatx plan                       # what apply would change, changes nothing
debloatx plan --preset all          # every tweak, including advanced ones
debloatx apply                      # apply the safe preset, asks first
debloatx apply hidden_files         # apply only the ids you name
debloatx undo                       # revert everything in the journal
debloatx export --preset safe --out safe.reg   # write a preset as a .reg patch
debloatx export --undo --out undo.reg          # write the journal's undo as a .reg patch
```

Add `--yes` to `apply` or `undo` to skip the prompt. Run `plan` first if you want to see every change before anything is written.

## FAQ

**Will this break Windows Update?**
It doesn't touch Windows Update, its services, or its settings.

**Does it need to stay running?**
No. It makes its changes and exits. Nothing runs in the background.

**Will it work on Windows 10?**
Not tested. The registry keys are the same on both, but the bundled apps and some settings differ. Open an issue if something doesn't work.

**A setting came back after a Windows update. What now?**
Windows updates sometimes reset settings. Open the window, press **refresh**, and apply again. The journal keeps the original values from the first time you applied.

**Can I see the code before I run it?**
Yes. The tweaks are in [`src/catalog/`](src/catalog), one file per category. The window and the command line share that same list.

## Building

You need Rust (stable) on Windows.

```powershell
scripts\check.ps1                   # format, clippy, and tests, the same as CI
cargo build --release --features gui
scripts\build_release.ps1           # zip and SHA256SUMS.txt in dist/
```

The window is behind the `gui` feature, so the default build stays small.

## Releases

Pushing a tag like `v0.1.0` builds the zip and opens a **draft** release with the checksums attached. Review it on GitHub, then publish it.

## Repository layout

| folder | contents |
| --- | --- |
| `src/` | the library, the window, and the command line. See [docs/architecture.md](docs/architecture.md). |
| `src/catalog/` | every tweak, one file per category |
| `src/gui/` | the window |
| `src/backend/` | Windows registry and Store app code, plus stubs for other systems |
| `src/i18n/` | loads the translations |
| `locales/` | one JSON file per language |
| `patches/` | generated `.reg` patch files |
| `docs/` | tweaks, architecture, patch files, the journal format, and the window |
| `tests/` | integration tests, including checks that the patches, docs, and translations match |
| `examples/` | `list_catalog`, which prints the catalog without touching the registry |
| `site/` | the project page, and a browser version of the patch builder |
| `tools/` | `check_patch.py` checks a `.reg` file on its own |
| `scripts/` | `check.ps1` and `check.sh` run the checks, `build_release.ps1` packs a release, `verify_release.ps1` checks a download |
| `flake.nix`, `Makefile` | Nix build and development shell, and the common tasks |
| `packaging/` | package manager manifests, with a release checklist |
| `.github/` | CI and release workflows, and issue and pull request templates |

## Languages in this repo

The project uses Rust for the program, TypeScript and JavaScript for the page, HTML and CSS for its layout, Python for its checks, PowerShell and Bash for scripts, Nix and Docker for Linux builds, XML for the Chocolatey package, and YAML for CI and package manifests. [docs/development.md](docs/development.md) says what each one does and how it's checked.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Translations are the easiest place to start.

## Credits

debloatx is its own code, but it learned from the projects that came before it: [Win11Debloat](https://github.com/Raphire/Win11Debloat), [privacy.sexy](https://github.com/undergroundwires/privacy.sexy), [Sophia Script](https://github.com/farag2/Sophia-Script-for-Windows), and [WinUtil](https://github.com/ChrisTitusTech/winutil). The way they name settings, present choices, and explain risks shaped this project.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
