# Tweaks

Every tweak has an id, a level, and a category. `debloatx list` shows the same information for your machine, with whether each tweak is already applied.

- **safe**: doesn't change how Windows behaves day to day. This is the default preset.
- **advanced**: can remove something you might use, or needs an administrator terminal. Only included with `--preset all`.

## Privacy

| id | level | what it does | undo |
| --- | --- | --- | --- |
| `advertising_id` | safe | turns off the advertising id | restores the old value |
| `tailored_experiences` | safe | stops tailored experiences from diagnostic data | restores the old value |
| `start_suggestions` | safe | hides suggestions in the start menu | restores the old value |
| `silent_app_installs` | safe | stops silent app installs | restores the old value |
| `lock_screen_ads` | safe | turns off ads on the lock screen | restores the old value |
| `tips_notifications` | safe | stops Windows tips notifications | restores the old value |
| `bing_search` | safe | stops Bing results in start menu search | restores the old value |
| `telemetry_policy` | advanced, admin | limits diagnostic data to the lowest level | restores the old value |

## AI

| id | level | what it does | undo |
| --- | --- | --- | --- |
| `copilot_policy` | safe | turns off Windows Copilot | restores the old value |
| `copilot_button` | safe | hides the Copilot button on the taskbar | restores the old value |

## Explorer and taskbar

| id | level | what it does | undo |
| --- | --- | --- | --- |
| `file_extensions` | safe | shows file extensions in Explorer | restores the old value |
| `hidden_files` | safe | shows hidden files in Explorer | restores the old value |
| `taskbar_widgets` | safe | hides the widgets button on the taskbar | restores the old value |
| `taskbar_chat` | safe | hides the chat button on the taskbar | restores the old value |

## Apps

Removing an app can't be undone by DebloatX. Reinstall it from the Microsoft Store.

| id | level | what it does | undo |
| --- | --- | --- | --- |
| `bing_news` | safe | removes the news app | reinstall from the store |
| `bing_weather` | safe | removes the weather app | reinstall from the store |
| `zune_music` | safe | removes the groove music app | reinstall from the store |
| `zune_video` | safe | removes the movies and tv app | reinstall from the store |
| `get_started` | safe | removes the get started tips app | reinstall from the store |
| `solitaire` | advanced | removes the solitaire collection app | reinstall from the store |
