//! Windows Copilot tweaks.

use super::keys;
use super::types::{Action, Category, Hive, Level, Tweak};

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "copilot_policy",
        category: Category::Ai,
        level: Level::Safe,
        title: "turn off windows copilot",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::COPILOT_POLICY,
            name: "TurnOffWindowsCopilot",
            value: 1,
        },
    },
    Tweak {
        id: "copilot_button",
        category: Category::Ai,
        level: Level::Safe,
        title: "hide the copilot button on the taskbar",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::EXPLORER,
            name: "ShowCopilotButton",
            value: 0,
        },
    },
];
