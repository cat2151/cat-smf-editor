//! The list previews a row's layout without writing a file, and Escape or × brings back the
//! layout from before it opened, a mouse arrangement included.
use super::*;
use crate::store::layout::{Watch, parse};
use crate::view::dock::{Host, Layout, Node, ViewKind};
use crate::view::patterns::workspace_tests::{frame, key, request_close, verification_song};
use eframe::egui::{Key, Modifiers};
use egui_tiles::{Container, Tile};

const ROOT: egui::ViewportId = egui::ViewportId::ROOT;
const FILE: &str = "[root]\nrow = [{ view = \"event_list\" }, { view = \"score\" }]\n\
    [[window]]\ntitle = \"Dock\"\nrect = [0, 0, 600, 400]\nview = \"mixer\"\n";
const SECOND: &str = "[root]\nview = \"event_list\"\n\
    [[window]]\nrect = [10, 20, 500, 300]\ncolumn = [{ view = \"mixer\" }, { view = \"score\" }]\n";

struct Fixture {
    a: App,
    c: egui::Context,
    directory: tempfile::TempDir,
}

/// A song whose layout comes from `layout.toml` in a fresh directory, drawn once.
fn fixture() -> Fixture {
    let (mut a, c, ..) = verification_song();
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("layout.toml"), FILE).unwrap();
    a.layout = Watch::open(directory.path());
    assert_eq!(a.layout.error, None);
    redraw(&mut a, &c);
    Fixture { a, c, directory }
}

fn redraw(a: &mut App, c: &egui::Context) {
    frame(a, c, ROOT, vec![]);
    frame(a, c, ROOT, vec![]);
}

/// Each file in the directory with its text, and each directory with no text.
fn files(directory: &std::path::Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            (path, text)
        })
        .collect();
    out.sort();
    out
}

/// Swaps the main window's two panes, as dragging a tab across does.
fn drag(a: &mut App) {
    let written = focus::written(a);
    let generation = a.layout.generation;
    let held = a.pane_tiles.held_mut(Host::Root);
    let mut tree = held.take(generation, &written.root);
    let root = tree.root().unwrap();
    let Some(Tile::Container(Container::Linear(linear))) = tree.tiles.get_mut(root) else {
        panic!("the main window is a row");
    };
    linear.children.reverse();
    held.put(tree, &[]);
}

fn dragged() -> Node {
    Node::Row(vec![
        (Node::View(ViewKind::Score), 1.0),
        (Node::View(ViewKind::EventList), 1.0),
    ])
}

fn rows() -> Vec<Row> {
    vec![
        Row {
            label: "first".into(),
            spec: Ok(Spec::default()),
            entry: None,
        },
        Row {
            label: "second".into(),
            spec: Ok(parse(SECOND).unwrap()),
            entry: None,
        },
    ]
}

fn layout_of(a: &App, spec: &Spec) -> Layout {
    spec.resolve(a.note_mode, a.track_view.split.is_some())
}

fn press(f: &mut Fixture, k: Key) {
    key(&mut f.a, &f.c, viewport(), k, Modifiers::NONE);
    redraw(&mut f.a, &f.c);
}

fn opened(rows: Vec<Row>) -> (Fixture, Vec<(std::path::PathBuf, String)>) {
    let mut f = fixture();
    drag(&mut f.a);
    redraw(&mut f.a, &f.c);
    assert_eq!(focus::root(&f.a).root, dragged());
    let before = files(f.directory.path());
    open(&mut f.a, t("layout_history"), rows);
    redraw(&mut f.a, &f.c);
    assert_eq!(
        crate::view::commands::root_owner(&f.a),
        crate::view::commands::Screen::LayoutPicker
    );
    (f, before)
}

#[test]
fn down_previews_the_next_row_and_escape_restores_the_dragged_layout() {
    let (mut f, before) = opened(rows());
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &Spec::default()));
    press(&mut f, Key::ArrowDown);
    let second = layout_of(&f.a, &parse(SECOND).unwrap());
    assert_eq!(focus::root(&f.a), second);
    assert_eq!(
        files(f.directory.path()),
        before,
        "a preview writes no file"
    );
    press(&mut f, Key::Escape);
    assert!(!f.a.layout_picker.active());
    let shown = focus::root(&f.a);
    assert_eq!(shown.root, dragged());
    assert_eq!(shown.docks, layout_of(&f.a, &parse(FILE).unwrap()).docks);
    assert_eq!(files(f.directory.path()), before);
}

#[test]
fn closing_the_window_restores_the_dragged_layout() {
    let (mut f, before) = opened(rows());
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    request_close(&f.c, viewport());
    redraw(&mut f.a, &f.c);
    assert!(!f.a.layout_picker.active());
    assert_eq!(focus::root(&f.a).root, dragged());
    assert_eq!(files(f.directory.path()), before);
}

#[test]
fn escape_on_the_first_row_keeps_the_arrangement() {
    let (mut f, _) = opened(rows());
    press(&mut f, Key::Escape);
    assert!(!f.a.layout_picker.active());
    assert_eq!(focus::root(&f.a).root, dragged());
}

#[test]
fn enter_keeps_the_previewed_layout() {
    let (mut f, before) = opened(rows());
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::Enter);
    assert!(!f.a.layout_picker.active());
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &parse(SECOND).unwrap()));
    let layout = f.directory.path().join("layout.toml");
    assert_eq!(
        std::fs::read_to_string(&layout).unwrap(),
        before.iter().find(|(path, _)| *path == layout).unwrap().1,
        "the app never writes layout.toml"
    );
}

/// The layout the fixture shows after `drag`.
fn dragged_spec() -> Spec {
    Spec {
        root: Some(dragged()),
        docks: parse(FILE).unwrap().docks,
    }
}

fn history(f: &Fixture) -> Vec<Spec> {
    let directory = f.directory.path().join(crate::store::layout::HISTORY);
    crate::store::layout::history::entries(&directory)
        .unwrap()
        .into_iter()
        .map(|entry| entry.snapshot.unwrap().spec)
        .collect()
}

fn kept(f: &Fixture) -> Option<Spec> {
    let path = f.directory.path().join(crate::store::layout::KEPT);
    let text = std::fs::read_to_string(path).ok()?;
    Some(parse(&text).unwrap())
}

fn confirmed() -> Fixture {
    let (mut f, _) = opened(rows());
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::Enter);
    assert!(!f.a.layout_picker.active());
    f
}

#[test]
fn confirming_archives_the_layout_before_preview() {
    let f = confirmed();
    assert_eq!(history(&f), vec![dragged_spec()]);
    assert_eq!(kept(&f), Some(parse(SECOND).unwrap()));
}

#[test]
fn a_confirmed_layout_survives_a_restart() {
    let f = confirmed();
    let restarted = Watch::open(f.directory.path());
    assert_eq!(restarted.error, None);
    assert_eq!(restarted.spec, parse(SECOND).unwrap());
}

#[test]
fn the_app_does_not_read_its_own_kept_layout_again() {
    let mut f = confirmed();
    let generation = f.a.layout.generation;
    f.a.layout
        .poll(std::time::Instant::now() + crate::store::layout::POLL * 4);
    assert_eq!(f.a.layout.generation, generation);
    assert_eq!(history(&f).len(), 1);
}

#[test]
fn a_layout_toml_saved_after_the_kept_layout_wins() {
    let f = confirmed();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(10);
    let path = f.directory.path().join("layout.toml");
    std::fs::write(&path, FILE).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(later)
        .unwrap();
    assert_eq!(
        Watch::open(f.directory.path()).spec,
        parse(FILE).unwrap(),
        "editing layout.toml by hand takes over"
    );
}

#[test]
fn saving_layout_toml_after_confirming_wins() {
    let mut f = confirmed();
    let path = f.directory.path().join("layout.toml");
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(10))
        .unwrap();
    let later = std::time::Instant::now() + crate::store::layout::POLL * 4;
    crate::store::layout::poll(&mut f.a, later);
    redraw(&mut f.a, &f.c);
    assert_eq!(f.a.layout.error, None);
    assert_eq!(f.a.layout.spec, parse(FILE).unwrap());
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &parse(FILE).unwrap()));
}

/// Enter on the second row, which needs the kept layout written.
fn confirming_fails(f: &mut Fixture) {
    press(f, Key::ArrowDown);
    press(f, Key::ArrowDown);
    press(f, Key::Enter);
    assert!(f.a.layout_picker.active(), "the list stays open");
    assert!(f.a.layout_picker.0.as_ref().unwrap().error.is_some());
    assert_eq!(
        focus::root(&f.a),
        layout_of(&f.a, &parse(SECOND).unwrap()),
        "the preview stays"
    );
    press(f, Key::Escape);
    assert!(!f.a.layout_picker.active());
}

#[test]
fn a_kept_layout_that_cannot_be_written_is_not_confirmed() {
    let (mut f, _) = opened(rows());
    // A directory where the kept layout goes keeps it from being replaced.
    std::fs::create_dir(f.directory.path().join(crate::store::layout::KEPT)).unwrap();
    confirming_fails(&mut f);
    assert_eq!(focus::root(&f.a).root, dragged());
    assert!(f.directory.path().join(crate::store::layout::KEPT).is_dir());
}

#[test]
fn without_a_directory_to_keep_it_in_nothing_is_confirmed() {
    let (mut a, c, ..) = verification_song();
    assert!(!a.layout.watching());
    redraw(&mut a, &c);
    let before = focus::root(&a);
    open(&mut a, t("layout_history"), rows());
    redraw(&mut a, &c);
    let mut f = Fixture {
        a,
        c,
        directory: tempfile::tempdir().unwrap(),
    };
    confirming_fails(&mut f);
    assert_eq!(focus::root(&f.a), before);
}

#[test]
fn saving_layout_toml_archives_the_dragged_layout_first() {
    let mut f = fixture();
    drag(&mut f.a);
    redraw(&mut f.a, &f.c);
    let path = f.directory.path().join("layout.toml");
    std::fs::write(&path, SECOND).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(10))
        .unwrap();
    let later = std::time::Instant::now() + crate::store::layout::POLL * 4;
    crate::store::layout::poll(&mut f.a, later);
    assert_eq!(f.a.layout.spec, parse(SECOND).unwrap());
    assert_eq!(history(&f), vec![dragged_spec()]);
    assert_eq!(f.a.layout.error, None);
}

#[test]
fn exit_archives_the_layout_in_use() {
    let mut f = fixture();
    drag(&mut f.a);
    redraw(&mut f.a, &f.c);
    crate::store::layout::archive_in_use(&mut f.a);
    assert_eq!(history(&f), vec![dragged_spec()]);
}

#[test]
fn a_failed_archive_prevents_confirmation_and_escape_still_restores() {
    let (mut f, _) = opened(rows());
    // A file where the history's directory goes keeps it from being made.
    std::fs::write(f.directory.path().join(crate::store::layout::HISTORY), "").unwrap();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::Enter);
    assert!(f.a.layout_picker.active(), "the list stays open");
    assert!(f.a.layout_picker.0.as_ref().unwrap().error.is_some());
    assert_eq!(kept(&f), None, "nothing is kept");
    press(&mut f, Key::Escape);
    assert!(!f.a.layout_picker.active());
    assert_eq!(focus::root(&f.a).root, dragged());
}

#[test]
fn a_row_that_cannot_be_read_keeps_the_layout_and_cannot_be_kept() {
    let (mut f, _) = opened(vec![Row {
        label: "broken".into(),
        spec: Err("unreadable".into()),
        entry: None,
    }]);
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a).root, dragged());
    press(&mut f, Key::Enter);
    assert!(f.a.layout_picker.active(), "Enter keeps the list open");
    press(&mut f, Key::Escape);
    assert!(!f.a.layout_picker.active());
    assert_eq!(focus::root(&f.a).root, dragged());
}

#[test]
fn the_dock_windows_stay_shown_while_the_list_is_open() {
    let (mut f, _) = opened(rows());
    let dock = crate::view::dock::window::viewport(0);
    assert!(presentation::Native::Dock.visible(&f.a, &f.c, dock));
    assert!(!presentation::Native::Help.visible(&f.a, &f.c, crate::view::help::viewport()));
    press(&mut f, Key::Escape);
}

mod naming;
mod presets;
