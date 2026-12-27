//! Screen text comes from `locales/` (and the palette TOML); the source keeps none of its own.
#[path = "screen_text/lexer.rs"]
mod lexer;

use cat_smf_editor::i18n::contains_japanese;
use lexer::{Spanned, Token};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

/// Japanese that is data, not screen text: lyrics handed to VOICEVOX.
const JAPANESE_DATA: &[(&str, &[&str])] = &[(
    "src/voicevox/score.rs",
    &["ら", "ど", "ん", "ぐ", "り", "こ", "ろ"],
)];

/// Feature names and music terms, kept in English in both languages (ADR 0027), beyond the
/// palette's screen names.
const FEATURE_NAMES: &[&str] = &[
    "15-Minute Song Challenge",
    "A-B repeat",
    "Bypass",
    "Capture",
    "Inst. layers",
    "Instrument layers",
    "Loop",
    "Master effects",
    "MML / Chord progression",
    "Swing",
    "Tick",
    "Variation",
    "Vel",
];

/// Arguments of a widget call that are ids, not drawn text.
const NOT_DRAWN: &[(&str, &str)] = &[
    ("src/view/patterns/workspace/panel.rs", "create"),
    ("src/view/patterns/workspace/panel.rs", "keyboard"),
    ("src/view/patterns/workspace/panel.rs", "transport"),
    (
        "src/view/patterns/workspace/panel/candidates.rs",
        "new-pattern",
    ),
];

const KEY_NAMES: &[&str] = &[
    "Alt", "Ctrl", "Delete", "Enter", "Esc", "OK", "PageDown", "PageUp", "Shift", "Space", "Tab",
];

/// Methods and constructors whose string arguments are drawn as they are.
const METHODS: &[&str] = &[
    "button",
    "checkbox",
    "collapsing",
    "colored_label",
    "heading",
    "hint_text",
    "hyperlink_to",
    "label",
    "menu_button",
    "monospace",
    "on_disabled_hover_text",
    "on_hover_text",
    "radio",
    "radio_value",
    "selectable_label",
    "selectable_value",
    "shortcut_text",
    "small",
    "small_button",
    "strong",
    "text",
    "weak",
    "with_title",
];
const TYPES: &[&str] = &[
    "Button",
    "Checkbox",
    "Hyperlink",
    "Label",
    "RadioButton",
    "RichText",
    "SelectableLabel",
];
/// The Song panel's `button(ui, pane, id, label)`.
const FREE_FUNCTIONS: &[&str] = &["button"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Each non-test `.rs` under `src/`, as `src/…` with `/`, and its tokens outside test code.
fn sources() -> Vec<(String, Vec<Spanned>)> {
    let mut paths = Vec::new();
    walk(&root().join("src"), &mut paths);
    paths.sort();
    paths
        .into_iter()
        .filter_map(|path| {
            let relative = path.strip_prefix(root()).unwrap();
            if lexer::is_test_file(relative) {
                return None;
            }
            let name = relative.to_str().unwrap().replace('\\', "/");
            let tokens = lexer::lex(&std::fs::read_to_string(&path).unwrap());
            Some((name, lexer::without_test_code(tokens)))
        })
        .collect()
}

fn text(t: &Spanned) -> Option<&str> {
    match &t.token {
        Token::Text(text) => Some(text),
        _ => None,
    }
}

fn ident(t: &Spanned) -> Option<&str> {
    match &t.token {
        Token::Ident(word) => Some(word),
        _ => None,
    }
}

fn punct(t: Option<&Spanned>, c: char) -> bool {
    t.is_some_and(|t| t.token == Token::Punct(c))
}

#[test]
fn no_japanese_literal_outside_the_catalog() {
    let mut used = BTreeSet::new();
    let mut found = Vec::new();
    for (file, tokens) in sources() {
        for t in &tokens {
            let Some(text) = text(t).filter(|text| contains_japanese(text)) else {
                continue;
            };
            let data = JAPANESE_DATA
                .iter()
                .find(|(f, texts)| *f == file && texts.contains(&text));
            match data {
                Some(_) => _ = used.insert((file.clone(), text.to_owned())),
                None => found.push(format!("{file}:{}: {text:?}", t.line)),
            }
        }
    }
    assert!(
        found.is_empty(),
        "Japanese outside locales/:\n{}",
        found.join("\n")
    );
    for (file, texts) in JAPANESE_DATA {
        for text in *texts {
            assert!(
                used.contains(&(file.to_string(), text.to_string())),
                "Stale: {file} {text}"
            );
        }
    }
}

/// Every word is a key name, a single letter or a number.
fn only_keys(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .all(|w| w.len() == 1 || KEY_NAMES.contains(&w) || w.chars().all(|c| c.is_ascii_digit()))
}

fn screen_names() -> BTreeSet<String> {
    let toml: toml::Table = std::fs::read_to_string(root().join("config/command-palette.toml"))
        .unwrap()
        .parse()
        .unwrap();
    toml["screens"]
        .as_table()
        .unwrap()
        .values()
        .map(|name| name["en"].as_str().unwrap().to_owned())
        .collect()
}

/// The string literals handed straight to a widget call starting at `i`.
fn widget_literals(t: &[Spanned], i: usize) -> Vec<&Spanned> {
    let Some(name) = ident(&t[i]).filter(|_| punct(t.get(i + 1), '(')) else {
        return Vec::new();
    };
    let before = i.checked_sub(1).map(|b| &t[b]);
    let widget = if punct(before, '.') {
        METHODS.contains(&name)
    } else if punct(before, ':') {
        name == "new" && i >= 3 && ident(&t[i - 3]).is_some_and(|ty| TYPES.contains(&ty))
    } else {
        FREE_FUNCTIONS.contains(&name) && !before.and_then(ident).is_some_and(|w| w == "fn")
    };
    if !widget {
        return Vec::new();
    }
    let mut literals = Vec::new();
    let mut depth = 0;
    for t in &t[i + 1..] {
        match t.token {
            Token::Punct('(' | '[' | '{') => depth += 1,
            Token::Punct(')' | ']' | '}') => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            Token::Text(_) if depth == 1 => literals.push(t),
            _ => {}
        }
    }
    literals
}

#[test]
fn no_english_literal_handed_to_a_widget() {
    let screens = screen_names();
    let mut used = BTreeSet::new();
    let mut found = Vec::new();
    for (file, tokens) in sources() {
        for i in 0..tokens.len() {
            for t in widget_literals(&tokens, i) {
                let text = text(t).unwrap();
                if !text.chars().any(|c| c.is_ascii_alphabetic()) || only_keys(text) {
                    continue;
                }
                if screens.contains(text) || FEATURE_NAMES.contains(&text) {
                    used.insert(text.to_owned());
                } else if NOT_DRAWN.contains(&(file.as_str(), text)) {
                    used.insert(format!("{file} {text}"));
                } else {
                    found.push(format!("{file}:{}: {text:?}", t.line));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "English handed to a widget:\n{}",
        found.join("\n")
    );
    for name in FEATURE_NAMES {
        assert!(used.contains(*name), "Stale feature name: {name}");
    }
    for (file, text) in NOT_DRAWN {
        assert!(
            used.contains(&format!("{file} {text}")),
            "Stale id: {file} {text}"
        );
    }
}

#[test]
fn the_lexer_skips_comments_and_test_code() {
    let source = r##"
// "コメント"
/* "ブロック /* 入れ子 */" */
fn a() { ui.label("Shown"); let c = 'x'; let l: &'static str = r#"raw "q""#; }
#[cfg(test)]
mod tests { fn b() { ui.label("テスト"); } }
#[cfg(test)]
ui.ctx().data_mut(|d| { d.insert("テスト") });
fn c() { ui.button("After\"quote"); }
"##;
    let tokens = lexer::without_test_code(lexer::lex(source));
    let texts: Vec<_> = tokens.iter().filter_map(text).collect();
    assert_eq!(texts, ["Shown", "x", "raw \"q\"", "After\\\"quote"]);
    let line = tokens
        .iter()
        .find(|t| text(t) == Some("After\\\"quote"))
        .unwrap()
        .line;
    assert_eq!(line, 9);
}
