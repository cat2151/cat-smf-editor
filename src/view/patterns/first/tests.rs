use super::*;
use crate::view::palette::tests::{app, frame, press};
use cat_smf_editor::score::pattern::{Catalog, operations};
fn bytes(a: &App) -> Vec<u8> {
    cat_smf_editor::smf_io::encode(&a.loaded.as_ref().unwrap().music).unwrap()
}
fn containers() -> App {
    let mut a = app();
    a.edit_tracks(|m| {
        operations::create_source(m)?;
        operations::create_source(m)?;
        Ok(())
    })
    .unwrap();
    a
}
#[test]
fn container_choice_enter_and_escape_are_keyboard_owned_and_cancel_is_nonmutating() {
    let mut a = containers();
    let c = egui::Context::default();
    let before = bytes(&a);
    open(&mut a).unwrap();
    frame(&mut a, &c, vec![]);
    assert!(a.patterns.confirming_creation());
    assert_eq!(bytes(&a), before);
    for k in [Key::I, Key::P, Key::A] {
        press(&mut a, &c, k);
        assert!(!a.mml_input.open);
        assert_eq!(bytes(&a), before);
    }
    press(&mut a, &c, Key::ArrowDown);
    let Choice::Container(chosen) = a.patterns.first.as_ref().unwrap().choices[1].0 else {
        panic!("second row is an existing container");
    };
    press(&mut a, &c, Key::Enter);
    assert!(!a.patterns.confirming_creation());
    let id = a.patterns.selected.unwrap();
    assert_eq!(
        Catalog::read(&a.loaded.as_ref().unwrap().music)
            .unwrap()
            .patterns[&id]
            .container,
        chosen
    );
    assert!(a.patterns.editing.as_ref().unwrap().standalone);
    a.undo_music().unwrap();
    assert_eq!(bytes(&a), before);
    open(&mut a).unwrap();
    press(&mut a, &c, Key::Escape);
    assert!(!a.patterns.confirming_creation());
    assert_eq!(bytes(&a), before);
}
#[test]
fn first_choice_and_cancel_leave_normal_song_and_undo_intact() {
    let mut a = app();
    let c = egui::Context::default();
    let before = bytes(&a);
    let undo = a.undo.available();
    open(&mut a).unwrap();
    frame(&mut a, &c, vec![]);
    assert_eq!(a.patterns.first.as_ref().unwrap().choices.len(), 3);
    assert_eq!(bytes(&a), before);
    press(&mut a, &c, Key::Escape);
    assert_eq!(bytes(&a), before);
    assert_eq!(a.undo.available(), undo);
}
#[test]
fn initial_pair_uses_supplied_drum_settings_and_preserves_normal_tracks_atomically() {
    let mut a = app();
    let normal = bytes(&a);
    let count = a.loaded.as_ref().unwrap().music.tracks.len();
    let patch = cat_smf_editor::score::instrument::Patch {
        drums: Some(Default::default()),
        layers: (0..4)
            .map(|i| cat_smf_editor::score::instrument::ResolvedLayer {
                settings: cat_smf_editor::instrument_layers::Layer {
                    id: i + 1,
                    ..Default::default()
                },
                instrument: None,
            })
            .collect(),
        ..Default::default()
    };
    library::initialize_with(&mut a, true, patch).unwrap();
    let music = &a.loaded.as_ref().unwrap().music;
    let catalog = Catalog::read(music).unwrap();
    assert_eq!(catalog.sources.len(), 2);
    assert_eq!(music.tracks.len(), count + 2);
    let p = &catalog.patterns[&a.patterns.selected.unwrap()];
    assert_eq!(music.tracks[p.track].name().as_deref(), Some("Drums"));
    assert!(a.loaded.as_ref().unwrap().patches[p.track].drums.is_some());
    let mut original = music.clone();
    original.tracks.truncate(count);
    assert_eq!(cat_smf_editor::smf_io::encode(&original).unwrap(), normal);
    a.undo_music().unwrap();
    assert_eq!(bytes(&a), normal);
}
/// The texts of the choice dialog, drawn after its sizing pass.
fn drawn(a: &mut App) -> Vec<String> {
    let c = egui::Context::default();
    let mut texts = vec![];
    for _ in 0..2 {
        let out = crate::egui_frame::headless(c.run_pass(Default::default(), |ctx| show(a, ctx)));
        texts = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
    }
    texts
}
fn shows_heading(a: &mut App) -> bool {
    let heading = cat_smf_editor::i18n::t("song_choose_instrument");
    drawn(a).iter().any(|text| text == heading)
}
#[test]
fn instrument_choice_has_title_and_container_choice_does_not() {
    let mut a = app();
    open(&mut a).unwrap();
    assert!(shows_heading(&mut a));
    let mut a = containers();
    open(&mut a).unwrap();
    assert!(!shows_heading(&mut a));
}
#[test]
fn both_choice_dialogs_are_english() {
    use cat_smf_editor::i18n::{contains_japanese, t};
    for mut a in [app(), containers()] {
        open(&mut a).unwrap();
        let texts = drawn(&mut a);
        assert!(!texts.is_empty());
        let japanese: Vec<_> = texts
            .iter()
            .filter(|text| contains_japanese(text))
            .collect();
        assert!(japanese.is_empty(), "{japanese:?}");
    }
    let rows = choices(&containers()).unwrap();
    for (choice, key) in [
        (Choice::New(true), "song_new_drums"),
        (Choice::Kit, "song_new_kit"),
    ] {
        assert!(rows.contains(&(choice, t(key).to_owned())), "{rows:?}");
    }
}
#[test]
fn first_drum_pattern_keeps_song_visible_while_the_grid_owns_keys() {
    let mut a = app();
    let c = egui::Context::default();
    let patch = cat_smf_editor::score::instrument::Patch {
        drums: Some(Default::default()),
        layers: (0..4)
            .map(|i| cat_smf_editor::score::instrument::ResolvedLayer {
                settings: cat_smf_editor::instrument_layers::Layer {
                    id: i + 1,
                    ..Default::default()
                },
                instrument: None,
            })
            .collect(),
        ..Default::default()
    };
    library::initialize_with(&mut a, true, patch).unwrap();
    let _ = crate::egui_frame::headless(
        c.run_pass(Default::default(), |ctx| library::input(&mut a, ctx)),
    );
    frame(&mut a, &c, vec![]);
    assert!(crate::view::drums::is_open(&a));
    assert_eq!(crate::view::commands::owner(&a, &c), Screen::Drums);
    assert!(crate::view::analysis::companion_visible(&a, &c));
    assert!(!a.patterns.workspace.song_cell.focus);
    let id = a.patterns.editing.as_ref().unwrap().pattern;
    assert!(
        super::super::workspace::choices(&a, super::super::workspace::Pane::Song)
            .iter()
            .any(|(p, _)| *p
                == cat_smf_editor::score::scene::arrangement::PatternOrScene::Pattern(id))
    );
    let track = a.track;
    press(&mut a, &c, Key::Enter);
    assert!(cat_smf_editor::score::drums::active(
        &a.loaded.as_ref().unwrap().visible().tracks[track],
        480,
        0,
        0
    ));
}
#[test]
fn new_rows_appear_only_when_no_container_of_that_kind_is_unused() {
    let mut a = containers();
    let rows: Vec<_> = choices(&a).unwrap().into_iter().map(|(c, _)| c).collect();
    assert!(!rows.contains(&Choice::New(false)));
    assert!(rows.contains(&Choice::New(true)));
    let patch = cat_smf_editor::score::instrument::Patch {
        drums: Some(Default::default()),
        layers: (0..4)
            .map(|i| cat_smf_editor::score::instrument::ResolvedLayer {
                settings: cat_smf_editor::instrument_layers::Layer {
                    id: i + 1,
                    ..Default::default()
                },
                instrument: None,
            })
            .collect(),
        ..Default::default()
    };
    library::add_container_with(&mut a, Some(patch)).unwrap();
    assert!(
        !choices(&a)
            .unwrap()
            .iter()
            .any(|(c, _)| *c == Choice::New(true))
    );
}
#[test]
fn palette_new_container_adds_one_without_patterns_beside_empty_ones_and_undoes() {
    use crate::view::patterns::workspace_tests::command;
    let mut a = containers();
    let c = egui::Context::default();
    let before = bytes(&a);
    command(&mut a, &c, egui::ViewportId::ROOT, "container.new");
    assert!(a.load_error.is_none(), "{:?}", a.load_error);
    let music = &a.loaded.as_ref().unwrap().music;
    let catalog = Catalog::read(music).unwrap();
    assert_eq!(catalog.sources.len(), 3);
    assert!(catalog.patterns.is_empty());
    let id = a.patterns.container.unwrap();
    let track = catalog.tracks[&id];
    assert_eq!(track, music.tracks.len() - 1);
    assert_eq!(music.tracks[track].name().as_deref(), Some("Init Saw 2"));
    a.undo_music().unwrap();
    assert_eq!(bytes(&a), before);
}
#[test]
fn new_container_gets_a_numbered_name_and_undoes_with_its_pattern() {
    let mut a = containers();
    let before = bytes(&a);
    library::add_container_with(&mut a, None).unwrap();
    let music = &a.loaded.as_ref().unwrap().music;
    let p = &Catalog::read(music).unwrap().patterns[&a.patterns.selected.unwrap()];
    assert_eq!(music.tracks[p.track].name().as_deref(), Some("Init Saw 2"));
    a.undo_music().unwrap();
    assert_eq!(bytes(&a), before);
}
