//! The edit screens drawn in English, tooltips included, have no Japanese.
use super::language::{assert_english, drawn};
use crate::view::commands::Screen;
use crate::view::palette::tests::{self as palette, windows::fixture};
use eframe::egui::{self, Key};

/// What `screen`'s palette fixture draws in the root window.
fn shown(screen: Screen) -> Vec<String> {
    let (mut a, c, _) = fixture(screen).unwrap();
    drawn(&mut a, &c)
}

#[test]
fn every_edit_screen_is_english() {
    let before = shown(Screen::Main);
    let cases: [(Screen, &[&str]); 14] = [
        (Screen::Layers, &[]),
        (Screen::LayerInput, &[]),
        (Screen::Drums, &["drum_loop_tooltip", "drum_solo_tooltip"]),
        (Screen::DrumInput, &[]),
        (Screen::DrumCreate, &[]),
        (Screen::Effects, &[]),
        (Screen::Mml, &[]),
        (Screen::Note, &[]),
        (Screen::Lyrics, &[]),
        (Screen::Trill, &[]),
        (Screen::Voicevox, &["voicevox_official_page"]),
        (
            Screen::MacroEditor,
            &["macro_duplicate", "macro_confirm", "macro_cancel"],
        ),
        (Screen::ParameterPicker, &[]),
        (Screen::ParameterInput, &[]),
    ];
    for (screen, expected) in cases {
        let texts = shown(screen);
        // The note field edits the cell in place, so it draws the event list's own texts.
        assert!(
            screen == Screen::Note || texts.iter().any(|text| !before.contains(text)),
            "{screen:?}: nothing new drawn"
        );
        assert_english(&format!("{screen:?}"), &texts, expected);
    }
}

#[test]
fn the_singer_picker_and_the_external_editor_are_english() {
    // With a voice already listed the picker starts no engine, which in a test would fail and
    // send the picker on to the engine wizard.
    let mut a = crate::view::tests::app(cat_smf_editor::edit::tracks::new_song());
    a.voicevox.catalog.fixture = Some(vec![cat_smf_editor::voicevox::voice::Voice {
        name: "Singer".into(),
        style_name: "Normal".into(),
        ..Default::default()
    }]);
    crate::view::voicevox::singer::open(&mut a);
    let c = egui::Context::default();
    let texts = drawn(&mut a, &c);
    assert_english(
        "singer",
        &texts,
        &[
            "voicevox_singer_heading",
            "voicevox_confirm",
            "voicevox_cancel",
        ],
    );
    a.voicevox.catalog.error = Some("engine stopped".into());
    let texts = drawn(&mut a, &c);
    assert_english("singer retry", &texts, &["voicevox_fetch_again"]);

    let mut a = palette::app();
    let c = egui::Context::default();
    palette::open(&mut a, &c);
    palette::choose(&mut a, &c, "editor.register");
    palette::press(&mut a, &c, Key::Enter);
    assert!(a.command_input.is_open());
    let texts = drawn(&mut a, &c);
    assert_english("external editor", &texts, &["command_external_editor"]);
}
