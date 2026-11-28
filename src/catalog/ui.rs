//! File Explorer and taskbar tweaks.

use super::keys;
use super::types::{Action, Category, Hive, Level, Tweak};

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "file_extensions",
        category: Category::Ui,
        level: Level::Safe,
        title: "show file extensions in explorer",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::EXPLORER,
            name: "HideFileExt",
            value: 0,
        },
    },
    Tweak {
        id: "hidden_files",
        category: Category::Ui,
        level: Level::Safe,
        title: "show hidden files in explorer",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::EXPLORER,
            name: "Hidden",
            value: 1,
        },
    },
    Tweak {
        id: "taskbar_widgets",
        category: Category::Ui,
        level: Level::Safe,
        title: "hide the widgets button on the taskbar",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::EXPLORER,
            name: "TaskbarDa",
            value: 0,
        },
    },
    Tweak {
        id: "taskbar_chat",
        category: Category::Ui,
        level: Level::Safe,
        title: "hide the chat button on the taskbar",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::EXPLORER,
            name: "TaskbarMn",
            value: 0,
        },
    },
];
