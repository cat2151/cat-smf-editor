//! The main screen's dialogs and menus drawn in English, tooltips included, have no Japanese.
use crate::{app::App, view::files::Action};
use cat_smf_editor::i18n::{contains_japanese, t};
use eframe::egui;

/// Puts the app into the state that shows one screen.
type Open = fn(&mut App);

/// Everything the main view draws after `open`, tooltips included.
fn screen(app: &mut App, open: impl FnOnce(&mut App)) -> Vec<String> {
    open(app);
    drawn(app, &egui::Context::default())
}

/// Everything the main view draws in `ctx`, every tooltip shown without hovering.
pub(crate) fn drawn(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    ctx.memory_mut(|m| m.set_everything_is_visible(true));
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 900.0),
        )),
        ..Default::default()
    };
    // A new area, the dialog's and then each of its tooltips', is sized invisibly on its first pass.
    for _ in 0..2 {
        let _ = crate::egui_frame::headless(ctx.run_ui(input(), |ui| crate::view::show(app, ui)));
    }
    let output = crate::egui_frame::headless(ctx.run_ui(input(), |ui| crate::view::show(app, ui)));
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// Each of `expected`'s keys is drawn, and nothing drawn has Japanese.
pub(crate) fn assert_english(name: &str, texts: &[String], expected: &[&str]) {
    let missing: Vec<_> = expected
        .iter()
        .filter(|key| !texts.iter().any(|text| text == t(key)))
        .collect();
    assert!(missing.is_empty(), "{name}: not drawn {missing:?}");
    let japanese: Vec<_> = texts
        .iter()
        .filter(|text| contains_japanese(text))
        .collect();
    assert!(japanese.is_empty(), "{name}: {japanese:?}");
}

fn app() -> App {
    crate::view::tests::app(cat_smf_editor::edit::tracks::new_song())
}

fn background() -> Vec<String> {
    screen(&mut app(), |_| {})
}

#[test]
fn the_settings_menu_and_its_tooltips_are_english() {
    let before = background();
    assert_english("main", &before, &[]);
    let texts = screen(&mut app(), crate::view::comma_menu::open);
    assert_english(
        "settings",
        &texts,
        &[
            "settings_auto_save",
            "settings_auto_save_tooltip",
            "settings_tempo_curve_maximized_tooltip",
            "settings_piano_roll_maximized_tooltip",
            "settings_meta_text_tooltip",
            "settings_program_target_tooltip",
            "settings_mascot",
            "settings_analysis_tooltip",
            "settings_analysis_reset_tooltip",
            "settings_voicevox_engine_tooltip",
        ],
    );
    let texts = screen(&mut app(), |a| {
        crate::view::comma_menu::open(a);
        a.comma_menu.program = true;
    });
    assert_english(
        "program change target",
        &texts,
        &[
            "settings_program_auto_tooltip",
            "settings_program_current_tooltip",
        ],
    );
}

#[test]
fn every_departure_confirmation_is_english() {
    let directory = std::env::temp_dir().join(format!("cat-smf-language-{}", std::process::id()));
    let cases: [(&str, Action, bool, bool, &[&str]); 9] = [
        (
            "enable auto save",
            Action::EnableAutoSave,
            false,
            false,
            &[
                "file_enable_auto_save_question",
                "file_enable_auto_save",
                "file_keep_editing_without_enabling",
            ],
        ),
        (
            "save as",
            Action::Save,
            true,
            false,
            &["file_save_as", "file_keep_editing_without_saving"],
        ),
        ("save", Action::Save, false, false, &["file_overwrite"]),
        (
            "retry save",
            Action::Save,
            false,
            true,
            &["file_retry_save"],
        ),
        (
            "quit",
            Action::Close,
            false,
            false,
            &[
                "file_overwrite_and_quit",
                "file_discard_and_quit",
                "file_keep_editing",
            ],
        ),
        (
            "retry quit",
            Action::Close,
            false,
            true,
            &["file_retry_save_and_quit"],
        ),
        (
            "new",
            Action::New,
            false,
            false,
            &["file_save_and_create", "file_discard_and_create"],
        ),
        (
            "retry new",
            Action::New,
            false,
            true,
            &["file_retry_save_and_create"],
        ),
        (
            "open",
            Action::Load("X:/other.mid".into()),
            false,
            false,
            &["file_overwrite_and_open", "file_discard_and_open"],
        ),
    ];
    for (name, action, untitled, failed, expected) in cases {
        let texts = screen(&mut app(), |a| {
            if untitled {
                a.saved = crate::store::saved::Document::untitled(
                    None,
                    &a.loaded.as_ref().unwrap().music,
                )
                .unwrap();
            }
            a.config.navigation.departure = Some(action);
            a.config.navigation.departure_error = failed.then(|| "disk full".into());
        });
        assert_english(name, &texts, expected);
    }
    let texts = screen(&mut app(), |a| {
        a.saved.directory = Some(directory.clone());
        a.config.navigation.departure = Some(Action::New);
        a.config.navigation.backup_tip_visible = true;
    });
    assert_english("backup tip", &texts, &["file_backup_tip"]);
    let texts = screen(&mut app(), |a| {
        a.saved.directory = Some(directory.clone());
        a.config.navigation.backup_notice = true;
    });
    assert_english(
        "backup notice",
        &texts,
        &["file_backup_tip", "file_backup_close"],
    );
}

#[test]
fn the_file_dialogs_and_the_edit_style_choice_are_english() {
    let cases: [(&str, Open, &[&str]); 4] = [
        (
            "no notes for the instrument",
            |a| a.player_selection.no_notes_error = true,
            &[
                "player_no_program_heading",
                "player_no_notes",
                "player_close",
            ],
        ),
        (
            "invalid smf",
            |a| a.invalid_smf_name = Some("bad.md".into()),
            &["file_invalid_smf", "file_invalid_smf_close"],
        ),
        (
            "missing last file",
            |a| a.missing_last_mid = Some("X:/gone.mid".into()),
            &[
                "file_last_missing",
                "file_last_missing_new",
                "file_last_missing_quit",
            ],
        ),
        (
            "edit style",
            crate::view::edit_style::open,
            &[
                "edit_style_heading",
                "edit_style_pattern",
                "edit_style_direct",
                "edit_style_keys",
            ],
        ),
    ];
    for (name, open, expected) in cases {
        assert_english(name, &screen(&mut app(), open), expected);
    }
}

#[test]
fn the_move_menus_recent_files_rename_and_selection_are_english() {
    let before = background();
    let cases: [(&str, Open); 6] = [
        ("two columns", |a| a.track_view.split_open = true),
        ("go", |a| a.track_view.go_open = true),
        ("go track list", |a| {
            a.track_view.go_open = true;
            a.track_view.track_list = true;
        }),
        ("recent files", |a| {
            a.recent.open = true;
            a.recent.history.entries = vec![crate::store::recent::Entry {
                path: "X:/music/song.mid".into(),
                opened: 0,
                title: "Title".into(),
                seconds: 100.0,
                tracks: 4,
            }];
        }),
        ("track rename", |a| crate::view::track_rename::begin(a, 0)),
        (
            "event selection menu",
            crate::view::event_selection::tests::open_menu,
        ),
    ];
    for (name, open) in cases {
        let texts = screen(&mut app(), open);
        assert!(
            texts.iter().any(|text| !before.contains(text)),
            "{name}: nothing new drawn"
        );
        assert_english(name, &texts, &[]);
    }
}
