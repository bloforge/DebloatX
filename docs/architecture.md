# Architecture

debloatx is a library with a thin command-line layer on top. The library holds all the logic, so it can be tested without running the binary.

## Layers

From the bottom up:

| layer | folder | job |
| --- | --- | --- |
| catalog | `src/catalog/` | the data: every tweak, its category, level, and target value |
| preset | `src/preset.rs` | which tweaks `safe` and `all` include |
| backend | `src/backend/` | the platform layer: registry values and Store apps on Windows, stubs elsewhere |
| journal | `src/journal/` | the undo record, saved after each change |
| engine | `src/engine.rs` | decides what's pending, applies one tweak, reverts one entry. Prints nothing. |
| export | `src/export/` | writes and reads `.reg` patch files |
| output | `src/output.rs` | terminal printing and the yes/no prompt |
| commands | `src/commands/` | one file per subcommand, which ties the layers together |
| cli | `src/cli.rs` | argument definitions |
| entry | `src/main.rs` | parses arguments and dispatches. Nothing else. |

Dependencies only point down. The catalog knows nothing about the backend, and the engine doesn't print.

## Adding a tweak

1. Pick the category file in `src/catalog/`, or add a new one and register it in `catalog/mod.rs`.
2. Add a `Tweak` with a unique id, a level, and a short title with no trailing period.
3. Run `cargo test`. The catalog tests check ids, titles, and admin levels.
4. Add the id to `docs/tweaks.md`. A test fails if it's missing.
5. Regenerate the patch files, as described in `patches/README.md`. A test fails if they're stale.

## Platform code

Windows code is in `src/backend/windows/`, split into `registry.rs` and `appx.rs`. Everything else uses `src/backend/other.rs`, which fails with one clear message. The library still builds and its tests still run on other systems.

## Testing

- Unit tests sit next to the code they test.
- `tests/` holds integration tests. They check the patch files and docs against the catalog, and run the real binary's `export` command.
- `examples/list_catalog.rs` prints the catalog without touching the registry.
