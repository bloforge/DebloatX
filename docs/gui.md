# The window

`debloatx-gui.exe` is the main way to use debloatx. It shows every tweak, grouped by category, and does the same work as the command line.

## Using it

1. Open the window. Pending tweaks in the safe preset start out selected.
2. Tick or untick tweaks. `select safe`, `select none`, and `show advanced` change what's ticked or shown.
3. Press **apply N selected**. A dialog lists every change first. Nothing is written until you press **apply** in that dialog.
4. Watch the log at the bottom. Each line is one change, or the reason it failed.
5. If you want to undo, press **undo everything**. It reverts the journal, newest change first.

## Languages

The language picker is in the top bar. The window starts in your system language if it's one of the eight shipped languages, and English otherwise. Your choice is saved in `%LOCALAPPDATA%\debloatx\settings.json`.

The command line always prints English, so scripts get the same output everywhere.

## About

**about** shows the version, the license, a link to the source and releases, a link to help with translations, and a note that DebloatX isn't affiliated with Microsoft.

## What the labels mean

- **applied** and **pending** show the current state of each setting, read from the registry or the Store when the window opens or you press **refresh**.
- **unknown** means the setting couldn't be read. This happens on systems other than Windows.
- **advanced** tweaks can remove something you might use. They're hidden until you tick **show advanced**.
- **admin** tweaks change machine-wide settings. They need the window to run as administrator. If it doesn't, those lines fail in the log and nothing else is affected.
- **removes an app** tweaks can't be undone from the window. Reinstall the app from the Microsoft Store.

## Saving a selection

**save selection as .reg** writes the ticked tweaks to `debloatx-selection.reg` in the folder the window was started from. It's a plain text patch file. Read it, then import it with regedit or `reg import`. See [patches.md](patches.md).

## Building

The window is behind the `gui` feature, so the default build stays small.

```powershell
cargo build --release --features gui --bin debloatx-gui
```

The window code lives in `src/gui/`:

| file | job |
| --- | --- |
| `mod.rs` | opens the window |
| `app.rs` | the layout, the list, the footer, and the confirm dialog |
| `worker.rs` | runs apply and undo on a background thread, so the window keeps drawing |

It calls the same `catalog`, `engine`, `journal`, and `export` modules as the command line. A change to the engine shows up in both.
