//! Screen text in Japanese or English, chosen once at startup.
//!
//! Before `initialize`, and in tests, the text is English.
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    sync::OnceLock,
};

mod catalog;

type Messages = BTreeMap<String, String>;

struct Catalog {
    language: &'static str,
    messages: Messages,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn placeholders(text: &str) -> Result<BTreeSet<String>, String> {
    let mut result = BTreeSet::new();
    let mut rest = text;
    while let Some((_, tail)) = rest.split_once("{$") {
        let (name, tail) = tail.split_once('}').ok_or("Unclosed placeholder")?;
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("Invalid placeholder: {name}"));
        }
        result.insert(name.to_owned());
        rest = tail;
    }
    Ok(result)
}

/// `language` is a Windows LANGID; Japanese in any region is `ja`.
pub fn default_language(language: u16) -> &'static str {
    if language & 0x3ff == 0x11 { "ja" } else { "en" }
}

#[cfg(windows)]
pub fn os_language() -> &'static str {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: takes no arguments and only reads the user's setting.
    default_language(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(not(windows))]
pub fn os_language() -> &'static str {
    "en"
}

/// Removes `--lang ja|en` from `args`; without it the language is `default`.
pub fn arguments(
    args: impl IntoIterator<Item = OsString>,
    default: &'static str,
) -> Result<(Vec<OsString>, &'static str), String> {
    let mut args = args.into_iter();
    let mut rest = Vec::new();
    let mut language = None;
    while let Some(arg) = args.next() {
        if arg != "--lang" {
            rest.push(arg);
            continue;
        }
        if language.is_some() {
            return Err("--lang may only be specified once".into());
        }
        language = Some(match args.next().as_ref().and_then(|v| v.to_str()) {
            Some("ja") => "ja",
            Some("en") => "en",
            _ => return Err("--lang requires ja or en".into()),
        });
    }
    Ok((rest, language.unwrap_or(default)))
}

/// Fixes the language for the rest of the process.
pub fn initialize(language: &'static str) -> Result<(), String> {
    CATALOG
        .set(Catalog::embedded(language)?)
        .map_err(|_| "The language was already chosen".to_owned())
}

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| Catalog::embedded("en").expect("The embedded catalogs are valid"))
}

/// The language chosen at startup, `"ja"` or `"en"`.
pub fn language() -> &'static str {
    catalog().language
}

pub fn t(key: &str) -> &'static str {
    catalog()
        .messages
        .get(key)
        .unwrap_or_else(|| panic!("Missing translation key: {key}"))
}

pub fn render(key: &str, values: &[(&str, &str)]) -> String {
    fill(t(key), values)
}

/// Kana or kanji; lets tests check that the English screen has no Japanese left.
pub fn contains_japanese(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ff61}'..='\u{ff9f}')
    })
}

/// One pass, so a value that looks like a placeholder stays as it is.
fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut output = String::new();
    let mut rest = text;
    while let Some((head, tail)) = rest.split_once("{$") {
        output.push_str(head);
        let (name, tail) = tail.split_once('}').expect("Validated placeholder");
        let value = values
            .iter()
            .find(|(key, _)| *key == name)
            .unwrap_or_else(|| panic!("Missing value for {{${name}}}"));
        output.push_str(value.1);
        rest = tail;
    }
    output.push_str(rest);
    output
}

#[cfg(test)]
mod tests;
