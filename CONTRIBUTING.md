# Contributing

Thanks for looking at debloatx. Small fixes can go straight to a pull request. For a new tweak or a change to how something works, open an issue first so we can talk it through.

## Setup

You need Rust (stable) and a Windows machine to test the registry code. Everything else builds on any system.

```powershell
scripts\check.ps1
```

That runs formatting, clippy with warnings as errors, and the tests. CI runs the same checks.

## Adding a tweak

1. Put the tweak in the matching file in `src/catalog/`.
2. Give it a unique id, a level, and a title with no trailing period. Use the setting's name as the id, like `hidden_files` or `bing_search`, not the action.
3. Add it to `docs/tweaks.md`.
4. Regenerate the patch files, as described in `patches/README.md`.
5. Run `scripts\check.ps1`.

Machine-wide settings need `level: Advanced`. A test enforces that.

## Style

- Names are snake_case. Error messages are lowercase and don't end with a period.
- Keep changes focused. Don't reformat or rename code outside what the change needs.
- Add a changelog entry for anything users will notice.
- Write pull request descriptions in your own words, saying what changed and how you tested it.

## Pull requests

Fill in the template. Say whether you ran `apply` and `undo` on a real machine, and which Windows version you used.
