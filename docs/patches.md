# Patch files

A patch file is a `.reg` file. Windows' registry editor imports it, and it's plain text, so you can read every line before you run it. DebloatX can write two kinds:

- **preset patches** set every tweak in a preset to its target value. Ship one, review one, or use one on another machine.
- **undo patches** restore what the journal recorded on this machine.

## Writing one

```powershell
debloatx export --preset safe --out safe.reg
debloatx export --preset all --out all.reg
debloatx export --undo --out undo.reg
```

The file is UTF-16LE with a byte order mark and CRLF line endings, which is what regedit writes. Open it in a text editor and check the lines before importing.

## Importing one

Double-click the file, or run it from a terminal:

```powershell
reg import safe.reg
```

Keep these in mind:

- A patch file writes values directly, so **it doesn't add anything to the journal**. Use `debloatx undo` only for changes made with `apply`, or use an undo patch from `export --undo`.
- Machine-wide keys (`HKEY_LOCAL_MACHINE`) need an administrator terminal.
- Store apps can't be removed by a registry patch. The preset patch lists them as comments, and `debloatx apply <id>` removes them.

## Files in this repo

- `patches/safe.reg`: the safe preset.
- `patches/all.reg`: every tweak, including advanced ones.

Both are generated from the catalog, and a test fails if they go out of date. See `patches/README.md` for how to regenerate them.
