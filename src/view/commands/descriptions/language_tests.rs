//! Both languages in `config/command-palette.toml`: what is shown and what is searched.
use super::*;
use crate::view::commands::{self, Screen};
use cat_smf_editor::i18n::contains_japanese;

const BUNDLE: &str = include_str!("../../../../config/command-palette.toml");

/// Each name, tooltip and screen name needs both languages, or the file fails at that line.
#[test]
fn every_entry_has_both_languages() {
    let entries = parse(BUNDLE).unwrap();
    let screens = entries.screens.values();
    let texts = entries
        .commands
        .values()
        .flat_map(|text| [&text.name, &text.tooltip])
        .flatten();
    for text in screens.chain(texts) {
        assert!(!text.ja.is_empty() && !text.en.is_empty(), "{text:?}");
        assert!(!contains_japanese(&text.en), "{text:?}");
    }
    let line = |text: &str, from: &str| {
        let at = text.find(from).unwrap();
        text[..at].matches('\n').count() + 1
    };
    let help = "name = { ja = \"ヘルプ\", en = \"Help\" }";
    let tooltip =
        "tooltip = { ja = \"操作キーの一覧を開きます。\", en = \"Opens the list of keys.\" }";
    let main = "Main = { ja = \"Event list\", en = \"Event list\" }";
    let one_language = [
        (help, "name = { ja = \"ヘルプ\" }", "en"),
        (help, "name = { en = \"Help\" }", "ja"),
        (help, "name = \"ヘルプ\"", "invalid type"),
        (
            tooltip,
            "tooltip = { ja = \"操作キーの一覧を開きます。\" }",
            "en",
        ),
        (main, "Main = \"Event list\"", "invalid type"),
        (
            main,
            "Main = { ja = \"Event list\", en = \"Event list\", de = \"x\" }",
            "de",
        ),
    ];
    for (from, to, reason) in one_language {
        let broken = BUNDLE.replacen(from, to, 1);
        assert_ne!(broken, BUNDLE, "{from}");
        let error = parse(&broken).unwrap_err();
        let (at, message) = error.split_once(':').unwrap();
        assert_eq!(at.parse::<usize>().unwrap(), line(&broken, to), "{error}");
        assert!(message.contains(reason), "{error}");
    }
}

/// The name shown follows the language, and both languages' names are searched.
#[test]
fn the_name_in_either_language_finds_the_command() {
    let command = Command::plain(Screen::Global, "app.help", &[], |_, _| {});
    let help = tests::displayed(vec![command]).remove(0);
    assert_eq!(help.name, "Help");
    assert!(!contains_japanese(help.description()));
    for text in ["help", "Help", "ヘルプ", "herupu"] {
        let mut query = commands::SearchQuery::default();
        query.update(text);
        assert!(help.matches_query(&query), "{text}");
    }
}
