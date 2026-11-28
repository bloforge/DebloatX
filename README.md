Turn off Windows telemetry, ads, and bundled apps. Every change is recorded, so you can undo it. You can also export any set of changes as a `.reg` file and read it before anything runs.

# debloatx

![The debloatx window](assets/window.png)

Tick the tweaks you want, read the list of changes, and press apply. Undo is one button.

![Apply and undo from the window](assets/demo.gif)

`debloatx-gui.exe` is the main way to use debloatx. See [docs/gui.md](docs/gui.md).

```powershell
cargo build --release --features gui
```

## Status

Early. The catalog has 22 tweaks. The read-only commands (`list`, `plan`, `export`) have run on Windows 11. `apply` and `undo` have been tested on reversible settings, but not on app removals.

## Command line

The command line does the same work from a terminal, for scripts and people who prefer it.

```powershell
debloatx plan                       # see what the safe preset would change
debloatx apply                      # apply it, after a prompt
debloatx undo                       # revert everything in the journal
```

Run `plan` first. Every change is listed before anything is written.

## Usage

```powershell
debloatx list                       # every tweak, its level, and whether it's applied
debloatx list --json                # the same, as JSON for scripts
debloatx plan                       # the safe preset, changes nothing
debloatx plan --preset all          # every tweak, including advanced ones
debloatx apply                      # apply the safe preset, asks first
debloatx apply hidden_files         # apply only the ids you name
debloatx undo                       # revert everything in the journal
debloatx export --preset safe --out safe.reg   # write the safe preset as a .reg patch
debloatx export --undo --out undo.reg          # write the journal's undo as a .reg patch
```

Add `--yes` to `apply` or `undo` to skip the prompt. `apply` uses the `safe` preset unless you pass `--preset all` or name ids.

## Levels

- **safe** tweaks don't change how Windows behaves day to day.
- **advanced** tweaks can remove something you might use, or need an administrator terminal.

Full list: [docs/tweaks.md](docs/tweaks.md).

## Patch files

Patch files are `.reg` files, which regedit can import. They're plain text, so you can review every line first. This repo ships two:

- [`patches/safe.reg`](patches/safe.reg): the safe preset
- [`patches/all.reg`](patches/all.reg): every tweak

See [docs/patches.md](docs/patches.md) for how to write, import, and undo them.

## Undo

Each reversible change is saved to `%LOCALAPPDATA%\debloatx\journal.json` with the value it replaced. `undo` restores those values, newest first. Removed apps can't be restored from the tool, so reinstall them from the Store. The format is in [docs/journal.md](docs/journal.md).

The journal is saved after each change, so if something fails partway through, the changes that did apply can still be undone.

## Repository layout

| folder | contents |
| --- | --- |
| `src/` | the library and binary, split by layer. See [docs/architecture.md](docs/architecture.md). |
| `src/catalog/` | every tweak, one file per category |
| `src/backend/` | Windows registry and Store app code, plus stubs for other systems |
| `src/journal/` | the undo journal |
| `src/export/` | `.reg` patch file writing and reading |
| `src/commands/` | one file per subcommand |
| `tests/` | integration tests, including checks that the patches and docs match the catalog |
| `examples/` | `list_catalog`, which prints the catalog without touching the registry |
| `patches/` | generated `.reg` files, with instructions in `patches/README.md` |
| `docs/` | tweaks, architecture, patch files, and the journal format |
| `scripts/` | `check.ps1` runs the CI checks locally, `build_release.ps1` packs a release |
| `packaging/` | package manager manifests, with a release checklist |
| `.github/` | CI workflow and issue and pull request templates |

## Building

```powershell
scripts\check.ps1                   # fmt, clippy, and tests, same as CI
cargo build --release
scripts\build_release.ps1           # release zip in dist/
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
