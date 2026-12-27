//! Typing `layout` in the palette finds the presets, and the list it opens shows and keeps one.
use super::*;
use crate::store::layout::{KEPT, Spec, Watch, parse, presets};
use crate::view::dock::{focus, picker};
use crate::view::patterns::workspace_tests::{frame, key, text, verification_song};
use cat_smf_editor::i18n::t;

const ROOT: egui::ViewportId = egui::ViewportId::ROOT;
const ID: &str = "layout.show-presets";
const FILE: &str = "[root]\nview = \"event_list\"\n";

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
fn layout_in_the_palette_opens_the_presets_and_enter_keeps_the_first_one() {
    let (mut a, c, ..) = verification_song();
    a.external_editor.executable = None;
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("layout.toml"), FILE).unwrap();
    a.layout = Watch::open(directory.path());
    assert_eq!(a.layout.error, None);
    frame(&mut a, &c, ROOT, vec![]);
    frame(&mut a, &c, ROOT, vec![]);
    assert_eq!(focus::root(&a), shown(&a, &parse(FILE).unwrap()));
    let first = presets::load().unwrap().remove(0).spec.unwrap();
    assert_ne!(
        shown(&a, &first),
        shown(&a, &parse(FILE).unwrap()),
        "the preview must change what is shown"
    );

    key(&mut a, &c, ROOT, Key::P, Modifiers::CTRL | Modifiers::SHIFT);
    assert!(a.palette.is_open());
    assert!(
        matching(&mut a, "reiauto").contains(&ID.to_owned()),
        "Migemo"
    );
    assert!(matching(&mut a, "purisetto").contains(&ID.to_owned()));
    text(&mut a, &c, ROOT, "layout");
    for _ in 0..row_of(&mut a, ID) {
        press_in(&mut a, &c, ROOT, Key::ArrowDown);
    }
    press_in(&mut a, &c, ROOT, Key::Enter);
    assert!(!a.palette.is_open());
    assert_eq!(a.layout_picker.title(), Some(t("layout_presets")));

    press_in(&mut a, &c, picker::viewport(), Key::ArrowDown);
    assert_eq!(focus::root(&a), shown(&a, &first));
    assert!(
        !directory.path().join(KEPT).exists(),
        "a preview writes no file"
    );
    press_in(&mut a, &c, picker::viewport(), Key::Enter);
    assert!(!a.layout_picker.active());

    assert!(directory.path().join(KEPT).exists());
    assert_eq!(Watch::open(directory.path()).spec, first, "after a restart");
}
