//! The main window's panes under the mouse: tab bars, a tab dragged beside another pane, a
//! border dragged, and the arrangement lasting until the layout file is saved again.
use crate::app::App;
use crate::view::dock::{Host, Node, ViewKind, focus};
use crate::view::patterns::workspace_tests::{frame, key, verification_song};
use eframe::egui::{self, Key, Modifiers, Pos2, Rect};
use std::time::{Duration, SystemTime};

mod dock;

const ROOT: egui::ViewportId = egui::ViewportId::ROOT;
const SOURCE: &str = include_str!("../../../../config/layout.toml");

/// The author's main window: the event list beside a column of the other views.
fn main_window() -> &'static str {
    SOURCE.split("\n[[window]]").next().unwrap().trim_end()
}

const MAIN: [ViewKind; 5] = [
    ViewKind::EventList,
    ViewKind::TrackOverview,
    ViewKind::Score,
    ViewKind::PianoRoll,
    ViewKind::ParameterCurve,
];

fn app() -> (App, egui::Context) {
    let (mut a, c, ..) = verification_song();
    a.layout.spec = crate::store::layout::parse(SOURCE).unwrap();
    redraw(&mut a, &c);
    (a, c)
}

fn redraw(a: &mut App, c: &egui::Context) {
    frame(a, c, ROOT, vec![]);
    frame(a, c, ROOT, vec![]);
}

fn shapes(c: &egui::Context, id: egui::ViewportId) -> Vec<egui::epaint::ClippedShape> {
    c.data(|d| {
        d.get_temp::<Vec<egui::epaint::ClippedShape>>(egui::Id::unique(("workspace-shapes", id)))
    })
    .unwrap_or_default()
}

/// Where `text` is drawn in the window `id`.
fn text_in(c: &egui::Context, id: egui::ViewportId, text: &str) -> Option<Rect> {
    shapes(c, id).into_iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect()),
        _ => None,
    })
}

fn text(c: &egui::Context, text: &str) -> Option<Rect> {
    text_in(c, ROOT, text)
}

fn main(a: &App) -> &egui_tiles::Tree<ViewKind> {
    a.pane_tiles.held(Host::Root).unwrap().tree()
}

/// Where `view` draws, below its tab bar.
fn pane(a: &App, view: ViewKind) -> Rect {
    let tiles = &main(a).tiles;
    let id = tiles.find_pane(&view).unwrap_or_else(|| panic!("{view:?}"));
    tiles
        .rect(id)
        .unwrap_or_else(|| panic!("{view:?} not drawn"))
}

/// The tab group of `view`, its tab bar included.
fn group(a: &App, view: ViewKind) -> Rect {
    let tiles = &main(a).tiles;
    let id = tiles.find_pane(&view).unwrap();
    tiles.rect(tiles.parent_of(id).unwrap()).unwrap()
}

fn drag(a: &mut App, c: &egui::Context, from: Pos2, to: Pos2) {
    drag_in(a, c, ROOT, from, to);
}

/// Presses at `from` in the window `id`, moves over a few frames to `to` and lets go there.
fn drag_in(a: &mut App, c: &egui::Context, id: egui::ViewportId, from: Pos2, to: Pos2) {
    let press = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(a, c, id, vec![egui::Event::PointerMoved(from)]);
    frame(a, c, id, vec![press(from, true)]);
    for step in 1..=6 {
        let at = from.lerp(to, step as f32 / 6.0);
        frame(a, c, id, vec![egui::Event::PointerMoved(at)]);
    }
    frame(a, c, id, vec![press(to, false)]);
    redraw(a, c);
}

/// Drags the score's tab onto the right half of the event list's pane.
fn score_beside_the_list(a: &mut App, c: &egui::Context) {
    let tab = text(c, "score").expect("the score's tab").center();
    let list = group(a, ViewKind::EventList);
    drag(
        a,
        c,
        tab,
        egui::pos2(list.left() + list.width() * 0.75, list.center().y),
    );
}

fn beside_the_list(a: &App) -> bool {
    let (list, score) = (pane(a, ViewKind::EventList), pane(a, ViewKind::Score));
    score.left() >= list.right() - 1.0 && (score.top() - list.top()).abs() < 1.0
}

#[test]
fn every_pane_of_the_author_layout_draws_under_its_named_tab() {
    let (a, c) = app();
    for view in MAIN {
        let body = pane(&a, view);
        assert!(
            body.width() > 50.0 && body.height() > 20.0,
            "{view:?} {body:?}"
        );
        let group = group(&a, view);
        let tab = text(&c, view.name()).unwrap_or_else(|| panic!("no tab for {view:?}"));
        assert!(
            group.contains_rect(tab) && tab.bottom() <= body.top() + 1.0,
            "{view:?}: tab {tab:?} group {group:?} body {body:?}"
        );
    }
}

#[test]
fn a_lone_pane_has_no_tab_bar() {
    let (mut a, c) = app();
    a.layout.spec = crate::store::layout::parse("[root]\nview = \"event_list\"").unwrap();
    redraw(&mut a, &c);
    assert!(text(&c, "event_list").is_none());
    assert_eq!(
        pane(&a, ViewKind::EventList),
        group(&a, ViewKind::EventList)
    );
}

#[test]
fn a_tab_dropped_on_the_right_of_the_list_splits_it_and_f6_follows_the_new_order() {
    let (mut a, c) = app();
    assert!(!beside_the_list(&a));
    score_beside_the_list(&mut a, &c);
    assert!(beside_the_list(&a), "{:?}", focus::root(&a).root);
    assert_eq!(
        focus::root(&a).root.views(),
        [
            ViewKind::EventList,
            ViewKind::Score,
            ViewKind::TrackOverview,
            ViewKind::PianoRoll,
            ViewKind::ParameterCurve,
        ]
    );
    focus::set(&mut a, ViewKind::EventList);
    for next in [ViewKind::Score, ViewKind::TrackOverview] {
        key(&mut a, &c, ROOT, Key::F6, Modifiers::NONE);
        assert_eq!(focus::focused(&a), next);
    }
}

#[test]
fn a_dragged_border_resizes_the_panes_beside_it() {
    let (mut a, c) = app();
    let list = group(&a, ViewKind::EventList);
    let column = group(&a, ViewKind::TrackOverview);
    let border = egui::pos2((list.right() + column.left()) / 2.0, list.center().y);
    drag(&mut a, &c, border, border + egui::vec2(150.0, 0.0));
    let wider = group(&a, ViewKind::EventList);
    assert!(
        wider.width() > list.width() + 100.0,
        "{list:?} -> {wider:?}"
    );
}

fn write(path: &std::path::Path, text: &str, modified: SystemTime) {
    std::fs::write(path, text).unwrap();
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(modified)
        .unwrap();
}

/// More than one poll of the layout file apart.
fn wait_a_poll(a: &mut App, c: &egui::Context) {
    std::thread::sleep(crate::store::layout::POLL + Duration::from_millis(150));
    redraw(a, c);
}

#[test]
fn the_arrangement_lasts_until_the_layout_file_is_saved_again() {
    let (mut a, c) = app();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("layout.toml");
    let base = SystemTime::now() + Duration::from_secs(10);
    write(&path, main_window(), base);
    a.layout = crate::store::layout::Watch::at(path.clone(), directory.path());
    redraw(&mut a, &c);
    assert!(a.layout.error.is_none(), "{:?}", a.layout.error);
    let written = focus::written(&a).root;
    assert_eq!(written.views(), MAIN);
    assert_eq!(focus::root(&a).root, written);

    score_beside_the_list(&mut a, &c);
    assert!(beside_the_list(&a));
    wait_a_poll(&mut a, &c);
    assert!(beside_the_list(&a), "kept without a save");

    // The same panes saved again with other text bring the file's arrangement back.
    write(
        &path,
        &format!("{}\n# saved\n", main_window()),
        base + Duration::from_secs(1),
    );
    let read = a.layout.generation;
    wait_a_poll(&mut a, &c);
    assert!(a.layout.error.is_none(), "{:?}", a.layout.error);
    assert_eq!(a.layout.generation, read + 1);
    assert!(!beside_the_list(&a));
    assert_eq!(focus::root(&a).root, written);
}

#[test]
fn another_layout_written_in_place_rebuilds_the_tree() {
    let (mut a, c) = app();
    score_beside_the_list(&mut a, &c);
    assert!(beside_the_list(&a));
    a.layout.spec = crate::store::layout::parse(
        "[root]\nrow = [{ view = \"score\" }, { view = \"event_list\" }]",
    )
    .unwrap();
    redraw(&mut a, &c);
    assert!(matches!(&focus::root(&a).root, Node::Row(c) if c.len() == 2));
    assert!(pane(&a, ViewKind::Score).right() <= pane(&a, ViewKind::EventList).left() + 1.0);
}
