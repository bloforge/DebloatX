# Patches

Generated `.reg` files for the tweak catalog. See [docs/patches.md](../docs/patches.md) for how to use them.

## Files

| file | contents |
| --- | --- |
| `safe.reg` | every `safe` tweak |
| `all.reg` | every tweak, including `advanced` ones |

## Regenerating

These files are built from the catalog, so regenerate them whenever a tweak changes:

```powershell
cargo run --release -- export --preset safe --out patches/safe.reg
cargo run --release -- export --preset all --out patches/all.reg
```

`cargo test` checks that both files match the catalog. If that test fails, run the two commands above and commit the result.

Don't edit these files by hand. Your change would be lost the next time they're regenerated.
