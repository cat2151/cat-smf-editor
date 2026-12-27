//! Typing `layout` in the palette finds the layout history, and the list it opens shows and
//! keeps a layout from the history.
use super::*;
use crate::store::layout::{HISTORY, Spec, Watch, history as layouts, parse};
use crate::view::dock::{focus, picker};
use crate::view::patterns::workspace_tests::{frame, key, text, verification_song};

const ROOT: egui::ViewportId = egui::ViewportId::ROOT;
const ID: &str = "layout.show-history";
const FILE: &str = "[root]\nrow = [{ view = \"event_list\" }, { view = \"score\" }]\n";
const SAVED: &str = "[root]\nview = \"event_list\"\n";

fn press_in(a: &mut App, c: &egui::Context, id: egui::ViewportId, k: Key) {
    key(a, c, id, k, Modifiers::NONE);
    frame(a, c, ROOT, vec![]);
    frame(a, c, ROOT, vec![]);
}

fn shown(a: &App, spec: &Spec) -> crate::view::dock::Layout {
    spec.resolve(a.note_mode, a.track_view.split.is_some())
}

fn matching(a: &mut App, query: &str) -> Vec<String> {
    filter(
        &a.palette.commands,
        query,
        &mut a.palette.search,
        &a.palette.history,
    )
    .into_iter()
    .map(|i| a.palette.commands[i].id.clone())
    .collect()
}

#[test]
fn layout_in_the_palette_opens_the_history_and_enter_keeps_the_chosen_layout() {
    let (mut a, c, ..) = verification_song();
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("layout.toml"), FILE).unwrap();
    let saved = parse(SAVED).unwrap();
    layouts::save(&directory.path().join(HISTORY), &saved).unwrap();
    a.layout = Watch::open(directory.path());
    assert_eq!(a.layout.error, None);
    frame(&mut a, &c, ROOT, vec![]);
    frame(&mut a, &c, ROOT, vec![]);
    let before = shown(&a, &parse(FILE).unwrap());
    assert_eq!(focus::root(&a), before);

    key(&mut a, &c, ROOT, Key::P, Modifiers::CTRL | Modifiers::SHIFT);
    assert!(a.palette.is_open());
    assert!(
        matching(&mut a, "rireki").contains(&ID.to_owned()),
        "Migemo"
    );
    text(&mut a, &c, ROOT, "layout");
    for _ in 0..row_of(&mut a, ID) {
        press_in(&mut a, &c, ROOT, Key::ArrowDown);
    }
    press_in(&mut a, &c, ROOT, Key::Enter);
    assert!(!a.palette.is_open());
    assert!(a.layout_picker.active());

    press_in(&mut a, &c, picker::viewport(), Key::ArrowDown);
    assert_eq!(
        focus::root(&a),
        shown(&a, &Spec::default()),
        "the first row below the layout before preview is the built-in one"
    );
    press_in(&mut a, &c, picker::viewport(), Key::ArrowDown);
    assert_eq!(focus::root(&a), shown(&a, &saved));
    press_in(&mut a, &c, picker::viewport(), Key::Enter);
    assert!(!a.layout_picker.active());

    assert_eq!(Watch::open(directory.path()).spec, saved, "after a restart");
    let kept: Vec<_> = layouts::entries(&directory.path().join(HISTORY))
        .unwrap()
        .into_iter()
        .map(|entry| entry.snapshot.unwrap().spec)
        .collect();
    assert_eq!(kept.len(), 2);
    assert!(
        kept.contains(&parse(FILE).unwrap()),
        "the layout before preview"
    );
}

#[test]
fn the_history_is_listed_without_an_external_editor() {
    let mut a = app();
    a.external_editor.executable = None;
    let c = egui::Context::default();
    open(&mut a, &c);
    assert!(matching(&mut a, "layout").contains(&ID.to_owned()));
}
