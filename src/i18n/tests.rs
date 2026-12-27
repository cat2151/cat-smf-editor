use super::*;

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn checked_in_catalogs_have_identical_contracts() {
    catalog::parse_pair(catalog::EMBEDDED_EN, catalog::EMBEDDED_JA).unwrap();
    assert!(catalog::parse_pair("a = 'A'", "").is_err());
    assert!(catalog::parse_pair("", "a = 'A'").is_err());
    assert!(catalog::parse_pair("a = '{$x}'", "a = '{$y}'").is_err());
    assert!(catalog::parse_pair("a = '{$x'", "a = '{$x'").is_err());
    assert!(catalog::parse_pair("a = '{$x} {$y}'", "a = '{$y}{$x}'").is_ok());
}

#[test]
fn lang_argument_overrides_and_is_removed() {
    let (rest, language) =
        arguments(os(&["a.mid", "--lang", "ja", "--player", "p"]), "en").unwrap();
    assert_eq!(language, "ja");
    assert_eq!(rest, os(&["a.mid", "--player", "p"]));
    let (rest, language) = arguments(os(&["--lang", "en"]), "ja").unwrap();
    assert_eq!(language, "en");
    assert!(rest.is_empty());
}

#[test]
fn an_unknown_lang_is_an_error() {
    for args in [
        vec!["--lang"],
        vec!["--lang", "fr"],
        vec!["--lang", "--player"],
        vec!["--lang", "ja", "--lang", "en"],
    ] {
        assert!(arguments(os(&args), "en").is_err(), "{args:?}");
    }
}

#[test]
fn japanese_ui_language_defaults_to_ja() {
    assert_eq!(default_language(0x0411), "ja");
    assert_eq!(default_language(0x0409), "en");
    assert_eq!(default_language(0x0809), "en");
    let (_, language) = arguments(os(&["a.mid"]), default_language(0x0411)).unwrap();
    assert_eq!(language, "ja");
}

#[test]
fn render_replaces_each_placeholder_once() {
    assert_eq!(
        fill("{$a} and {$b}, {$a}", &[("a", "{$b}"), ("b", "B")]),
        "{$b} and B, {$b}"
    );
    assert_eq!(fill("plain", &[]), "plain");
}

#[test]
fn the_english_catalog_has_no_japanese() {
    let (en, _) = catalog::parse_pair(catalog::EMBEDDED_EN, catalog::EMBEDDED_JA).unwrap();
    for (key, text) in &en {
        assert!(!contains_japanese(text), "en.toml: {key}");
    }
    assert!(contains_japanese("ア") && contains_japanese("音") && !contains_japanese("0–127"));
}

#[test]
fn tests_read_english() {
    assert_eq!(language(), "en");
}
