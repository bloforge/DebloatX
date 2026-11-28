//! Privacy tweaks: advertising, diagnostic data, and suggestions.

use super::keys;
use super::types::{Action, Category, Hive, Level, Tweak};

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "advertising_id",
        category: Category::Privacy,
        level: Level::Safe,
        title: "turn off the advertising id",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::ADVERTISING_INFO,
            name: "Enabled",
            value: 0,
        },
    },
    Tweak {
        id: "tailored_experiences",
        category: Category::Privacy,
        level: Level::Safe,
        title: "stop tailored experiences from diagnostic data",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::PRIVACY,
            name: "TailoredExperiencesWithDiagnosticDataEnabled",
            value: 0,
        },
    },
    Tweak {
        id: "start_suggestions",
        category: Category::Privacy,
        level: Level::Safe,
        title: "hide suggestions in the start menu",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::CONTENT_DELIVERY,
            name: "SubscribedContent-338388Enabled",
            value: 0,
        },
    },
    Tweak {
        id: "silent_app_installs",
        category: Category::Privacy,
        level: Level::Safe,
        title: "stop silent app installs",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::CONTENT_DELIVERY,
            name: "SilentInstalledAppsEnabled",
            value: 0,
        },
    },
    Tweak {
        id: "lock_screen_ads",
        category: Category::Privacy,
        level: Level::Safe,
        title: "turn off ads on the lock screen",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::CONTENT_DELIVERY,
            name: "RotatingLockScreenEnabled",
            value: 0,
        },
    },
    Tweak {
        id: "tips_notifications",
        category: Category::Privacy,
        level: Level::Safe,
        title: "stop windows tips notifications",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::CONTENT_DELIVERY,
            name: "SubscribedContent-338389Enabled",
            value: 0,
        },
    },
    Tweak {
        id: "bing_search",
        category: Category::Privacy,
        level: Level::Safe,
        title: "stop bing results in start menu search",
        action: Action::Dword {
            hive: Hive::CurrentUser,
            key: keys::SEARCH,
            name: "BingSearchEnabled",
            value: 0,
        },
    },
    Tweak {
        id: "telemetry_policy",
        category: Category::Privacy,
        level: Level::Advanced,
        title: "limit diagnostic data to the lowest level",
        action: Action::Dword {
            hive: Hive::LocalMachine,
            key: keys::DATA_COLLECTION_POLICY,
            name: "AllowTelemetry",
            value: 0,
        },
    },
];
