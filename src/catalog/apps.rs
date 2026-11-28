//! Bundled Store apps that can be removed for the current user.

use super::types::{Action, Category, Level, Tweak};

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "bing_news",
        category: Category::Apps,
        level: Level::Safe,
        title: "remove the news app",
        action: Action::RemoveApp {
            package: "Microsoft.BingNews",
        },
    },
    Tweak {
        id: "bing_weather",
        category: Category::Apps,
        level: Level::Safe,
        title: "remove the weather app",
        action: Action::RemoveApp {
            package: "Microsoft.BingWeather",
        },
    },
    Tweak {
        id: "zune_music",
        category: Category::Apps,
        level: Level::Safe,
        title: "remove the groove music app",
        action: Action::RemoveApp {
            package: "Microsoft.ZuneMusic",
        },
    },
    Tweak {
        id: "zune_video",
        category: Category::Apps,
        level: Level::Safe,
        title: "remove the movies and tv app",
        action: Action::RemoveApp {
            package: "Microsoft.ZuneVideo",
        },
    },
    Tweak {
        id: "get_started",
        category: Category::Apps,
        level: Level::Safe,
        title: "remove the get started tips app",
        action: Action::RemoveApp {
            package: "Microsoft.Getstarted",
        },
    },
    Tweak {
        id: "solitaire",
        category: Category::Apps,
        level: Level::Advanced,
        title: "remove the solitaire collection app",
        action: Action::RemoveApp {
            package: "Microsoft.MicrosoftSolitaireCollection",
        },
    },
];
