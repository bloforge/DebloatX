# The undo journal

Every change made by `apply` is written to a journal before the next one runs. By default the journal lives at:

```
%LOCALAPPDATA%\debloatx\journal.json
```

## Format

```json
{
  "entries": [
    {
      "id": "hidden_files",
      "kind": {
        "kind": "dword",
        "hive": "CurrentUser",
        "key": "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",
        "name": "Hidden",
        "previous": 0
      }
    },
    {
      "id": "bing_news",
      "kind": {
        "kind": "removed",
        "package": "Microsoft.BingNews"
      }
    }
  ]
}
```

- `dword` entries hold the value that was there before. `"previous": null` means the value didn't exist, so undo deletes it.
- `removed` entries record an app removal. They can't be restored from here.
- `hive` defaults to `CurrentUser` when it's missing, so journals from before machine-wide settings existed still load.

## Undo

`debloatx undo` walks the entries newest first. After each one it saves the journal again, so an interrupted undo can be run again without repeating finished steps.

## Editing by hand

Don't, unless you know what you're doing. Deleting an entry means that change can't be undone by the tool.
