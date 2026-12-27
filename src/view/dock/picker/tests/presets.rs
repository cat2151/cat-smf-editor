//! Rows that come from no history file, as the presets do: the list previews them without
//! writing a file, cancels back to the arrangement from before, and offers no naming or pinning.
use super::*;
use crate::store::layout::placement::Placement;

const PRESET: &str = "[root]\ncolumn = [{ view = \"score\" }, { view = \"event_list\" }]\n";

fn presets() -> Vec<Row> {
    [("one", PRESET), ("two", SECOND)]
        .into_iter()
        .map(|(label, text)| Row {
            label: label.into(),
            spec: Ok(parse(text).unwrap()),
            entry: None,
        })
        .collect()
}

/// The preset list over the fixture's layout after `drag`.
fn listed() -> (Fixture, Vec<(std::path::PathBuf, String)>) {
    let mut f = fixture();
    drag(&mut f.a);
    redraw(&mut f.a, &f.c);
    let before = files(f.directory.path());
    open(&mut f.a, t("layout_presets"), presets());
    redraw(&mut f.a, &f.c);
    assert_eq!(f.a.layout_picker.title(), Some(t("layout_presets")));
    (f, before)
}

/// The layout from before the list opened, docks included.
fn assert_restored(f: &Fixture) {
    assert!(!f.a.layout_picker.active());
    let shown = focus::root(&f.a);
    assert_eq!(shown.root, dragged());
    assert_eq!(shown.docks, layout_of(&f.a, &parse(FILE).unwrap()).docks);
}

#[test]
fn a_row_is_previewed_without_writing_and_escape_brings_everything_back() {
    let (mut f, before) = listed();
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &parse(PRESET).unwrap()));
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &parse(SECOND).unwrap()));
    assert_eq!(
        files(f.directory.path()),
        before,
        "a preview writes no file"
    );
    press(&mut f, Key::Escape);
    assert_restored(&f);
    assert_eq!(files(f.directory.path()), before);
}

#[test]
fn closing_the_window_cancels() {
    let (mut f, before) = listed();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    request_close(&f.c, viewport());
    redraw(&mut f.a, &f.c);
    assert_restored(&f);
    assert_eq!(files(f.directory.path()), before);
}

/// The presets of the file, each window placed by `rect` so the test does not depend on the
/// monitors connected.
fn file_presets() -> Vec<Row> {
    let presets = crate::store::layout::presets::load().unwrap();
    let mut rows = preset_rows(Ok(presets));
    for row in &mut rows {
        let spec = row.spec.as_mut().unwrap();
        for dock in &mut spec.docks {
            dock.placement = Placement::Desktop([0.0, 0.0, 800.0, 600.0]);
        }
    }
    rows
}

fn sorted(mut views: Vec<ViewKind>) -> Vec<ViewKind> {
    views.sort_by_key(|view| view.name());
    views
}

#[test]
fn every_preset_shows_the_panes_it_names() {
    let mut f = fixture();
    let rows = file_presets();
    let expected: Vec<(String, Spec)> = rows
        .iter()
        .map(|row| (row.label.clone(), row.spec.clone().unwrap()))
        .collect();
    let docks: Vec<usize> = expected.iter().map(|(_, spec)| spec.docks.len()).collect();
    assert_eq!(docks, [0, 0, 0, 0, 1]);
    let before = files(f.directory.path());
    open(&mut f.a, t("layout_presets"), rows);
    redraw(&mut f.a, &f.c);
    for (name, spec) in &expected {
        press(&mut f, Key::ArrowDown);
        let session = f.a.layout_picker.0.as_ref().unwrap();
        assert_eq!(session.error, None, "{name}");
        let shown = focus::root(&f.a);
        assert_eq!(
            sorted(shown.views()),
            sorted(layout_of(&f.a, spec).views()),
            "{name}"
        );
        assert_eq!(shown.docks.len(), spec.docks.len(), "{name}");
    }
    assert_eq!(files(f.directory.path()), before);
    press(&mut f, Key::Escape);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &parse(FILE).unwrap()));
}

#[test]
fn a_file_that_does_not_read_is_one_row_with_its_error() {
    let rows = preset_rows(crate::store::layout::presets::parse("[root]\n"));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, crate::store::layout::presets::FILE);
    assert!(rows[0].spec.is_err());
}

#[test]
fn a_preset_cannot_be_named_or_pinned() {
    let (mut f, before) = listed();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::F2);
    press(&mut f, Key::P);
    let session = f.a.layout_picker.0.as_ref().unwrap();
    assert!(session.naming.is_none());
    assert!(!session.can_name());
    assert_eq!(session.selected, 1);
    assert_eq!(files(f.directory.path()), before);
    press(&mut f, Key::Escape);
    assert_restored(&f);
}
