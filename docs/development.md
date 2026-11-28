# Development

debloatx uses several languages, each for the job it's best at. This page says what each one does and how it's checked. The shell script `scripts/check.sh` runs the non-Windows checks, and `scripts/check.ps1` runs the Windows ones. CI runs both.

| language | where | what it does | how it's checked |
| --- | --- | --- | --- |
| Dockerfile | `docker/Dockerfile` | builds the portable code on Linux, runs the tests, and produces a small image with the command line | `docker build` in CI |
| XML | `packaging/chocolatey/debloatx.nuspec` | the Chocolatey package description | read by `tools/check_versions.py`; the Chocolatey install script is checked by PowerShell's parser |
| Rust | `src/`, `tests/`, `examples/` | the tweak catalog, the undo journal, the registry and app code, the command line, and the window | `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check` |
| TypeScript | `site/test/build-reg.test.ts` | checks that the browser's `.reg` builder matches the program's patch files byte for byte | run with `node` 22.6 or later, which strips the types |
| JavaScript | `site/app.js` | builds the same `.reg` patch as the program, in the browser | the TypeScript test above imports it |
| HTML and CSS | `site/index.html`, `site/style.css` | the project page, with the tweak picker | opened through `make site`, and by eye |
| Python | `tools/` | `check_patch.py` checks a `.reg` file on its own; `check_versions.py` checks that every file has the same version; `release_notes.py` takes the notes for a release from the changelog | `python -m unittest discover -s tools` |
| PowerShell | `scripts/*.ps1` | Windows checks, the release package, and checking a download against its checksum | run by CI on Windows, and by hand |
| Bash | `scripts/check.sh`, `Makefile` | the checks on Linux, macOS, WSL, and inside Nix | run by CI on Ubuntu |
| Nix | `flake.nix` | builds the program and runs its tests on Linux | `nix build .#default` in CI |
| YAML | `.github/workflows/`, `packaging/winget/` | CI, the release workflow, and the winget manifests | CI runs the workflows; winget validates the manifests on submission |
| JSON | `locales/`, `site/data/catalog.json`, `packaging/scoop/` | translations, the catalog the page reads, and the Scoop manifest | the Rust tests read the translations; the JavaScript test reads the catalog |
| `.reg` | `patches/` | the patch files people import into the registry | `tests/patches_in_sync.rs` and `tools/check_patch.py` |
| Markdown | `README.md`, `docs/`, `CHANGELOG.md` | documentation | read in review |

## Keeping the catalog in sync

The tweak catalog is written once, in Rust, under `src/catalog/`. Two things are generated from it:

- `site/data/catalog.json`, which the page reads. Regenerate it with `make data`, or `cargo run -q --example catalog_json > site/data/catalog.json`.
- `patches/safe.reg` and `patches/all.reg`. Regenerate them with `make patches`.

The checks fail if either file is out of date. Regenerate both after any change to a tweak.

## Running the checks

```bash
bash scripts/check.sh        # Linux, macOS, WSL, or inside nix develop
```

```powershell
scripts\check.ps1            # Windows
```

The Windows check also builds the window with `--features gui`. The shell check doesn't, because the window needs graphics libraries that Linux CI doesn't install.

## Working on the page

```bash
make site                    # serves site/ at http://localhost:8000
```

The page loads `data/catalog.json` with `fetch`, so it has to be served. Opening `index.html` from a file won't load the tweak list.
