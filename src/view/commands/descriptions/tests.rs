use super::*;
use crate::view::commands::{self, Screen};

pub(crate) enum Work {
    Locate,
    Read,
    Bundle,
}

thread_local! {
    static ACTIVITY: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new([0; 3]) };
}

pub(crate) fn activity() -> [usize; 3] {
    ACTIVITY.get()
}

pub(crate) fn record(work: Work) {
    let mut counts = activity();
    counts[work as usize] += 1;
    ACTIVITY.set(counts);
}

pub(crate) const PREVIEW: &str =
    "Patternを試聴します。配置先はSongカーソル位置、conductorのテンポに従います。";

/// `text` in both languages, for fixtures that test search and display rather than language.
pub(crate) fn both(text: &str) -> String {
    format!("{{ ja = \"{text}\", en = \"{text}\" }}")
}

/// Search/display assertions use synthetic prose so users can freely edit the real file.
pub(crate) fn document() -> String {
    let mut text = String::new();
    for (id, name, tooltip) in [
        ("file.open", None, "ファイルを開きます。"),
        ("file.new", None, "説明本文。"),
        ("pattern.preview", Some("Preview pattern"), PREVIEW),
        ("pattern.record", Some("録音"), "Patternを録音します。"),
        (
            "song.open",
            Some("Pattern / Song"),
            "Pattern・Scene・Songを配置します。",
        ),
    ] {
        let name = name.map_or(String::new(), |name| format!("name = {}\n", both(name)));
        let tooltip = both(tooltip);
        text.push_str(&format!(
            "[[command]]\nids = [\"{id}\"]\n{name}tooltip = {tooltip}\n\n"
        ));
    }
    text
}

fn shown(text: &Option<Localized>) -> Option<&str> {
    text.as_ref().map(Localized::shown)
}

/// What the palette shows once the bundled wording is applied.
pub(crate) fn displayed(commands: Vec<Command>) -> Vec<Command> {
    let catalog = Catalog {
        entries: bundled(),
        ..Catalog::default()
    };
    catalog.apply(commands)
}

/// Every screen that has a palette, `Global` included.
pub(crate) fn screens() -> Vec<Screen> {
    let mut screens: Vec<_> = bundled().screens.keys().copied().collect();
    screens.push(Screen::Global);
    screens
}

fn command(screen: Screen, id: &str) -> Command {
    Command::plain(screen, id, &[], |_, _| {})
}

fn shared(entries: &Entries, id: &str) -> Text {
    entries.commands[&(id.to_owned(), None)].clone()
}

#[test]
fn definitions_keep_tooltips_verbatim_and_tolerate_editor_encodings() {
    assert!(bundled().commands.len() > 300);
    let entries = parse(&document()).unwrap();
    assert_eq!(entries.commands.len(), 5);
    assert_eq!(
        shown(&shared(&entries, "file.open").tooltip),
        Some("ファイルを開きます。")
    );
    assert_eq!(shared(&entries, "file.open").name, None);
    let source = document().replace("ファイルを開きます。", "一行目 二行目\\n\\n次の段落");
    assert_eq!(
        shown(&shared(&parse(&source).unwrap(), "file.open").tooltip),
        Some("一行目 二行目\n\n次の段落")
    );
    let edited = format!("\u{feff}{}", source.replace('\n', "\r\n"));
    assert_eq!(parse(&edited).unwrap(), parse(&source).unwrap());
}

#[test]
fn one_item_serves_every_id_and_a_screen_entry_wins_per_field() {
    let catalog = Catalog {
        entries: Arc::new(
            parse(
                r#"
[[command]]
ids = ["app.undo", "edit.undo"]
name = { ja = "元に戻す", en = "Undo" }
tooltip = { ja = "共有説明。", en = "Shared." }

[[command]]
ids = ["app.undo"]
screen = "Song"
name = { ja = "Songを戻す", en = "Undo in Song" }

[[command]]
ids = ["placement.play"]
screen = "Scene"
tooltip = { ja = "Scene説明。", en = "Scene prose." }
"#,
            )
            .unwrap(),
        ),
        ..Catalog::default()
    };
    let commands = catalog.apply(vec![
        command(Screen::Global, "app.undo"),
        command(Screen::Main, "edit.undo"),
        command(Screen::Song, "app.undo"),
        command(Screen::Scene, "placement.play"),
        command(Screen::Song, "placement.play"),
        command(Screen::Main, "unlisted"),
    ]);
    let shown: Vec<_> = commands
        .iter()
        .map(|c| (c.name.as_str(), c.description()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Undo", "Shared."),
            ("Undo", "Shared."),
            ("Undo in Song", "Shared."),
            ("placement.play", "Scene prose."),
            ("placement.play", ""),
            ("unlisted", ""),
        ]
    );
}

#[test]
fn search_words_follow_the_same_inheritance_and_ignore_case() {
    let catalog = Catalog {
        entries: Arc::new(
            parse(
                r#"
[[command]]
ids = ["shared"]
search = "Shared WORD"

[[command]]
ids = ["shared"]
screen = "Song"
search = "song word"

[[command]]
ids = ["shared"]
screen = "Scene"
name = { ja = "Scene名", en = "Scene NAME" }
"#,
            )
            .unwrap(),
        ),
        ..Catalog::default()
    };
    let commands = catalog.apply(vec![
        command(Screen::Main, "shared"),
        command(Screen::Song, "shared"),
        command(Screen::Scene, "shared"),
    ]);
    let searched: Vec<_> = commands.iter().map(|c| c.search.as_str()).collect();
    // The name in the other language follows the search words.
    assert_eq!(
        searched,
        ["shared word", "song word", "shared word scene名"]
    );
}

#[test]
fn every_screen_has_a_name_and_a_missing_one_shows_the_variant() {
    assert_eq!(bundled().screens.len(), 46);
    let shown = displayed(vec![command(Screen::Song, "x")]);
    let song = bundled().screens[&Screen::Song].shown().to_owned();
    assert_eq!(shown[0].label(), format!("{song}: x"));
    let catalog = Catalog {
        entries: Arc::new(parse(&document()).unwrap()),
        ..Catalog::default()
    };
    let commands = catalog.apply(vec![
        command(Screen::Song, "x"),
        command(Screen::Global, "x"),
    ]);
    assert_eq!(commands[0].label(), "Song: x");
    assert_eq!(commands[1].label(), "x");
}

#[test]
fn text_id_binds_generated_rows_to_one_definition() {
    let catalog = Catalog {
        entries: Arc::new(
            parse(&format!(
                "[[command]]\nids = [\"family\"]\nname = {}\n",
                both("族")
            ))
            .unwrap(),
        ),
        ..Catalog::default()
    };
    let commands = catalog.apply(vec![
        command(Screen::Main, "family-1").text_id("family"),
        command(Screen::Main, "family-2").text_id("family"),
    ]);
    assert_eq!(commands[0].name, "族");
    assert_eq!(commands[1].name, "族");
}

#[test]
fn broken_entries_fail_with_line_numbers_instead_of_silently_disappearing() {
    let duplicated = "Duplicate command ID";
    let empty = t("palette_text_empty");
    for (from, to, reason) in [
        ("ids = [\"file.new\"]", "ids = [\"file.open\"]", duplicated),
        (
            "ids = [\"file.open\"]",
            "ids = [\"file.open\", \"file.open\"]",
            duplicated,
        ),
        (
            "ids = [\"file.open\"]",
            "ids = []",
            t("palette_command_id_missing"),
        ),
        (
            "ids = [\"file.open\"]",
            "ids = [\"\"]",
            t("palette_command_id_missing"),
        ),
        ("ids = [\"file.open\"]\n", "", "ids"),
        ("ファイルを開きます。", "", empty),
        ("en = \"ファイルを開きます。\"", "en = \"\"", empty),
        (
            "tooltip = { ja = \"ファイルを開きます。\", en = \"ファイルを開きます。\" }\n",
            "",
            t("palette_text_required"),
        ),
        (
            "ids = [\"file.open\"]",
            "ids = [\"file.open\"]\nsearch = \"\"",
            empty,
        ),
        (
            "[[command]]\nids = [\"file.open\"]",
            "[screens]\nMain = { ja = \"\", en = \"x\" }\n\n[[command]]\nids = [\"file.open\"]",
            t("palette_screen_name_empty"),
        ),
        (
            "[[command]]\nids = [\"file.open\"]",
            "[screens]\nTypo = { ja = \"x\", en = \"x\" }\n\n[[command]]\nids = [\"file.open\"]",
            "unknown variant",
        ),
        (
            "ids = [\"file.open\"]",
            "ids = [\"file.open\"]\nscreen = \"Typo\"",
            "unknown variant",
        ),
        (
            "ids = [\"file.open\"]",
            "ids = [\"file.open\"]\ntooltp = \"x\"",
            "tooltp",
        ),
        ("ids = [\"file.open\"]", "ids = [\"file.open\"", "]"),
    ] {
        let source = document().replacen(from, to, 1);
        assert_ne!(source, document(), "{from}");
        let error = parse(&source).unwrap_err();
        assert!(error.contains(reason), "{from}: {error}");
        assert!(
            error.split(':').next().unwrap().parse::<usize>().is_ok(),
            "{error}"
        );
    }
    assert!(parse("").is_err());
    let same_id_elsewhere = format!(
        "{}[[command]]\nids = [\"file.open\"]\nscreen = \"Song\"\nname = {}\n",
        document(),
        both("x")
    );
    assert!(parse(&same_id_elsewhere).is_ok());
}

#[test]
fn scoped_play_and_real_dynamic_rows_get_their_own_explanations() {
    let mut catalog = Catalog::default();
    let mut error = None;
    catalog.reload(&mut error);
    assert!(error.is_none(), "{error:?}");
    let key = |screen| ("placement.play".to_owned(), Some(screen));
    for screen in [Screen::Scene, Screen::Song] {
        let commands = catalog.apply(vec![command(screen, "placement.play")]);
        assert_eq!(
            Some(commands[0].description()),
            shown(&catalog.entries.commands[&key(screen)].tooltip)
        );
    }
    assert!(
        catalog.apply(vec![command(Screen::Main, "placement.play")])[0]
            .description()
            .is_empty()
    );
    let mut app = crate::view::palette::tests::app();
    app.recent
        .history
        .entries
        .push(crate::store::recent::Entry {
            path: "X:/scores/example.mid".into(),
            opened: 0,
            title: String::new(),
            seconds: 0.0,
            tracks: 1,
        });
    for (screen, id, family) in [
        (Screen::Tracks, "track.entry-0", "track.entry"),
        (
            Screen::Recent,
            "recent.entry-X:/scores/example.mid",
            "recent.entry",
        ),
    ] {
        let commands = catalog.apply(commands::definitions(&app, screen));
        let command = commands.iter().find(|c| c.id == id).unwrap();
        assert_eq!(
            Some(command.description()),
            shown(&shared(&catalog.entries, family).tooltip)
        );
    }
}

#[test]
fn reload_is_atomic_preserves_last_good_data_and_recovers_from_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("command-palette.toml");
    let mut catalog = Catalog::at(path.clone());
    let mut error = None;
    catalog.reload(&mut error);
    assert!(error.is_none());
    assert_eq!(catalog.entries, bundled());
    assert!(!path.exists());
    std::fs::write(&path, document()).unwrap();
    catalog.reload(&mut error);
    assert!(error.is_none());
    let original = catalog.entries.clone();
    std::fs::write(
        &path,
        document().replace("ids = [\"file.new\"]", "ids = [\"file.open\"]"),
    )
    .unwrap();
    catalog.reload(&mut error);
    assert!(error.as_ref().unwrap().contains("Duplicate command ID"));
    assert_eq!(catalog.entries, original);
    std::fs::write(
        &path,
        document().replace("ファイルを開きます。", "変更後の説明。"),
    )
    .unwrap();
    // A different error must not be cleared by repairing this file.
    error = Some("別の処理のエラー".into());
    catalog.reload(&mut error);
    assert_eq!(error.as_deref(), Some("別の処理のエラー"));
    assert_eq!(
        shown(&shared(&catalog.entries, "file.open").tooltip),
        Some("変更後の説明。")
    );
    std::fs::remove_file(&path).unwrap();
    catalog.reload(&mut error);
    assert_eq!(error.as_deref(), Some("別の処理のエラー"));
    assert_eq!(catalog.entries, bundled());
    std::fs::write(&path, document()).unwrap();
    catalog.reload(&mut error);
    assert_eq!(error.as_deref(), Some("別の処理のエラー"));
    assert_eq!(catalog.entries, original);
}

#[test]
fn release_without_external_file_uses_bundled_prose_for_search_and_display() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("command-palette.toml");
    let mut catalog = Catalog::at(path.clone());
    let mut error = Some("無関係なエラー".into());
    catalog.reload(&mut error);
    assert_eq!(error.as_deref(), Some("無関係なエラー"));
    assert_eq!(catalog.entries, bundled());
    assert!(!path.exists());
    let commands = catalog.apply(vec![command(Screen::Global, "pattern.preview")]);
    let bundle = bundled();
    let prose = shared(&bundle, "pattern.preview").tooltip.unwrap().en;
    assert_eq!(commands[0].description(), prose);
    let mut search = commands::SearchQuery::default();
    search.update(&prose);
    assert!(commands[0].matches_query(&search));
    std::fs::write(&path, "broken").unwrap();
    catalog.reload(&mut error);
    assert!(
        error
            .as_ref()
            .unwrap()
            .contains(&path.display().to_string())
    );
    assert_eq!(catalog.entries, bundled());
    std::fs::remove_file(&path).unwrap();
    catalog.reload(&mut error);
    assert!(error.is_none());
    assert_eq!(catalog.entries, bundled());
}
