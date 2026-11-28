//! Translations for the window. Each language is one JSON file in `locales/`, compiled into the
//! program. Anything missing from a language falls back to English. The command line stays in
//! English, so its output is the same for scripts on every machine.

use serde::Deserialize;
use std::collections::HashMap;

pub const DEFAULT: &str = "en-US";

const SOURCES: &[(&str, &str)] = &[
    ("en-US", include_str!("../../locales/en-US.json")),
    ("de-DE", include_str!("../../locales/de-DE.json")),
    ("es-ES", include_str!("../../locales/es-ES.json")),
    ("fr-FR", include_str!("../../locales/fr-FR.json")),
    ("it-IT", include_str!("../../locales/it-IT.json")),
    ("pt-BR", include_str!("../../locales/pt-BR.json")),
    ("ru-RU", include_str!("../../locales/ru-RU.json")),
    ("zh-CN", include_str!("../../locales/zh-CN.json")),
];

#[derive(Debug, Clone, Deserialize)]
pub struct Strings {
    /// The language's own name, such as `Deutsch`.
    pub name: String,
    pub ui: HashMap<String, String>,
    pub tweaks: HashMap<String, String>,
}

fn parse(json: &str) -> Option<Strings> {
    serde_json::from_str(json).ok()
}

/// Every language the program ships, as (code, own name), in file order.
pub fn available() -> Vec<(&'static str, String)> {
    SOURCES
        .iter()
        .filter_map(|(code, json)| parse(json).map(|strings| (*code, strings.name)))
        .collect()
}

/// Picks the shipped language for a Windows locale name such as `de-DE` or `pt-PT`.
/// Languages match by their first part, so `pt-PT` uses the Brazilian Portuguese file.
pub fn match_locale(locale: &str) -> &'static str {
    let first = locale
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match first.as_str() {
        "de" => "de-DE",
        "es" => "es-ES",
        "fr" => "fr-FR",
        "it" => "it-IT",
        "pt" => "pt-BR",
        "ru" => "ru-RU",
        "zh" => "zh-CN",
        _ => DEFAULT,
    }
}

/// The language the system uses, or English when it can't be read.
pub fn system_language() -> &'static str {
    match system_locale() {
        Some(locale) => match_locale(&locale),
        None => DEFAULT,
    }
}

#[cfg(windows)]
fn system_locale() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(buffer: *mut u16, length: i32) -> i32;
    }
    let mut buffer = [0u16; 85];
    // SAFETY: the buffer is valid for `buffer.len()` UTF-16 units, which is what we pass in.
    let written = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if written <= 1 {
        return None;
    }
    // The count includes the terminating zero, which we leave out.
    Some(String::from_utf16_lossy(&buffer[..written as usize - 1]))
}

#[cfg(not(windows))]
fn system_locale() -> Option<String> {
    None
}

/// Looks up text for one language, falling back to English for anything it doesn't have.
pub struct Translator {
    code: &'static str,
    strings: Strings,
    english: Strings,
}

impl Translator {
    /// Loads a language by code. Unknown codes give English.
    pub fn new(code: &str) -> Self {
        let english = parse(SOURCES[0].1).expect("the English file must parse");
        let (code, strings) = match SOURCES.iter().find(|(known, _)| *known == code) {
            Some((known, json)) => (*known, parse(json).unwrap_or_else(|| english.clone())),
            None => (DEFAULT, english.clone()),
        };
        Self {
            code,
            strings,
            english,
        }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The language's own name, for the language picker.
    pub fn native_name(&self) -> &str {
        &self.strings.name
    }

    /// Text for a window key, such as `apply_selected`.
    pub fn ui<'a>(&'a self, key: &'a str) -> &'a str {
        lookup(&self.strings.ui, &self.english.ui, key)
    }

    /// Text for a window key with `{name}` placeholders filled in.
    pub fn ui_with(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut text = self.ui(key).to_string();
        for (name, value) in args {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }

    /// The title of a tweak, by its id.
    pub fn tweak<'a>(&'a self, id: &'a str) -> &'a str {
        lookup(&self.strings.tweaks, &self.english.tweaks, id)
    }
}

fn lookup<'a>(
    primary: &'a HashMap<String, String>,
    fallback: &'a HashMap<String, String>,
    key: &'a str,
) -> &'a str {
    primary
        .get(key)
        .or_else(|| fallback.get(key))
        .map(String::as_str)
        .unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    fn placeholders(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            let Some(end) = rest[start..].find('}') else {
                break;
            };
            found.push(rest[start..start + end + 1].to_string());
            rest = &rest[start + end + 1..];
        }
        found.sort();
        found
    }

    #[test]
    fn every_language_file_parses() {
        for (code, json) in SOURCES {
            assert!(parse(json).is_some(), "{code} does not parse");
        }
    }

    #[test]
    fn every_language_has_every_window_key() {
        let english = parse(SOURCES[0].1).unwrap();
        for (code, json) in SOURCES {
            let strings = parse(json).unwrap();
            for key in english.ui.keys() {
                assert!(
                    strings.ui.contains_key(key),
                    "{code} is missing ui key {key}"
                );
            }
            for key in english.tweaks.keys() {
                assert!(
                    strings.tweaks.contains_key(key),
                    "{code} is missing tweak {key}"
                );
            }
        }
    }

    #[test]
    fn every_tweak_in_the_catalog_has_a_title() {
        let english = parse(SOURCES[0].1).unwrap();
        for tweak in catalog::all() {
            assert!(
                english.tweaks.contains_key(tweak.id),
                "English has no title for {}",
                tweak.id
            );
        }
    }

    #[test]
    fn placeholders_match_english_in_every_language() {
        let english = parse(SOURCES[0].1).unwrap();
        for (code, json) in SOURCES {
            let strings = parse(json).unwrap();
            for (key, english_text) in &english.ui {
                let ours = placeholders(&strings.ui[key]);
                assert_eq!(
                    ours,
                    placeholders(english_text),
                    "{code} changes the placeholders of {key}"
                );
            }
        }
    }

    #[test]
    fn unknown_language_falls_back_to_english() {
        let translator = Translator::new("xx-XX");
        assert_eq!(translator.code(), DEFAULT);
        assert_eq!(translator.ui("refresh"), "refresh");
    }

    #[test]
    fn missing_text_falls_back_to_the_key() {
        let translator = Translator::new(DEFAULT);
        assert_eq!(translator.ui("no_such_key"), "no_such_key");
    }

    #[test]
    fn placeholders_are_filled_in() {
        let translator = Translator::new("de-DE");
        let text = translator.ui_with("apply_selected", &[("count", "3")]);
        assert!(text.contains('3'));
        assert!(!text.contains("{count}"));
    }

    #[test]
    fn locale_names_match_by_language() {
        assert_eq!(match_locale("de-DE"), "de-DE");
        assert_eq!(match_locale("pt-PT"), "pt-BR");
        assert_eq!(match_locale("zh_TW"), "zh-CN");
        assert_eq!(match_locale("ja-JP"), DEFAULT);
        assert_eq!(match_locale(""), DEFAULT);
    }

    #[test]
    fn every_shipped_language_is_listed() {
        let names = available();
        assert_eq!(names.len(), SOURCES.len());
        assert!(
            names
                .iter()
                .any(|(code, name)| *code == "de-DE" && name == "Deutsch")
        );
    }
}
