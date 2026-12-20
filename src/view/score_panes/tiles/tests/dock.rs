//! The author's dock window under the mouse: a tab dropped on another pane joins its tabs, and
//! the window's title lists the views in their new order.
use super::*;
use crate::view::dock::window::viewport;
use egui_tiles::{Container, Tile};

fn dock() -> egui::ViewportId {
    viewport(0)
}

/// The author's layout, its dock window placed by a rect: no monitor is attached here.
fn source() -> String {
    let (head, _) = SOURCE
        .rsplit_once("[window.monitor_placement]")
        .expect("the author's dock window");
    format!("{head}rect = [0, 0, 900, 900]\n")
}

fn tree(a: &App) -> &egui_tiles::Tree<ViewKind> {
    a.pane_tiles.held(Host::Dock(0)).unwrap().tree()
}

/// The tabs holding `view` in the dock window.
fn tabs_of(a: &App, view: ViewKind) -> egui_tiles::TileId {
    let tiles = &tree(a).tiles;
    let pane = tiles.find_pane(&view).unwrap_or_else(|| panic!("{view:?}"));
    let parent = tiles.parent_of(pane).unwrap();
    assert!(
        matches!(tiles.get(parent), Some(Tile::Container(Container::Tabs(_)))),
        "{view:?}"
    );
    parent
}

fn title(c: &egui::Context) -> Option<String> {
    c.data(|d| d.get_temp::<egui::ViewportBuilder>(egui::Id::unique(("window-builder", dock()))))
        .and_then(|builder| builder.title)
}

#[test]
fn a_tab_dropped_on_another_pane_of_a_dock_window_joins_its_tabs_and_the_title_follows() {
    let (mut a, c, ..) = verification_song();
    a.layout.spec = crate::store::layout::parse(&source()).unwrap();
    redraw(&mut a, &c);
    assert_eq!(
        title(&c).as_deref(),
        Some("cat-smf-editor · song · step_sequencer · keyboard · piano · mixer · analysis")
    );
    assert_ne!(tabs_of(&a, ViewKind::Mixer), tabs_of(&a, ViewKind::Song));

    let tab = text_in(&c, dock(), "mixer")
        .expect("the mixer's tab")
        .center();
    let song = tree(&a)
        .tiles
        .rect(tabs_of(&a, ViewKind::Song))
        .expect("the song's pane drawn");
    drag_in(&mut a, &c, dock(), tab, song.center());

    assert_eq!(tabs_of(&a, ViewKind::Mixer), tabs_of(&a, ViewKind::Song));
    let layout = focus::root(&a);
    assert_eq!(
        layout.docks[0].node.views(),
        [
            ViewKind::Song,
            ViewKind::Mixer,
            ViewKind::StepSequencer,
            ViewKind::Keyboard,
            ViewKind::Piano,
            ViewKind::Analysis,
        ]
    );
    assert_eq!(
        title(&c).as_deref(),
        Some("cat-smf-editor · song · mixer · step_sequencer · keyboard · piano · analysis")
    );
    // The main window's tree is its own.
    assert_eq!(layout.root, focus::written(&a).root);
}

#[test]
fn a_dock_window_named_by_the_file_keeps_its_name() {
    let (mut a, c, ..) = verification_song();
    let named = source().replacen("\n[[window]]", "\n[[window]]\ntitle = \"Sub\"", 1);
    a.layout.spec = crate::store::layout::parse(&named).unwrap();
    redraw(&mut a, &c);
    let tab = text_in(&c, dock(), "mixer")
        .expect("the mixer's tab")
        .center();
    let song = tree(&a).tiles.rect(tabs_of(&a, ViewKind::Song)).unwrap();
    drag_in(&mut a, &c, dock(), tab, song.center());
    assert_eq!(tabs_of(&a, ViewKind::Mixer), tabs_of(&a, ViewKind::Song));
    assert_eq!(title(&c).as_deref(), Some("Sub"));
}

/// The view in front of the tabs holding `view` in the dock window.
fn front(a: &App, view: ViewKind) -> ViewKind {
    let tabs = tabs_of(a, view);
    crate::view::dock::tiles::groups(tree(a))
        .into_iter()
        .find(|group| group.tile == tabs)
        .and_then(|group| group.active(tree(a)))
        .expect("a group of several tabs")
}

#[test]
fn a_view_joined_to_tabs_by_the_mouse_comes_to_the_front_when_its_key_focuses_it() {
    let (mut a, c, ..) = verification_song();
    a.layout.spec = crate::store::layout::parse(&source()).unwrap();
    redraw(&mut a, &c);
    let tab = text_in(&c, dock(), "mixer").unwrap().center();
    let song = tree(&a).tiles.rect(tabs_of(&a, ViewKind::Song)).unwrap();
    drag_in(&mut a, &c, dock(), tab, song.center());
    assert_eq!(tabs_of(&a, ViewKind::Mixer), tabs_of(&a, ViewKind::Song));

    // The song's tab in front, the focus back in the event list.
    let tab = text_in(&c, dock(), "song").unwrap().center();
    drag_in(&mut a, &c, dock(), tab, tab);
    focus::set(&mut a, ViewKind::EventList);
    redraw(&mut a, &c);
    assert_eq!(front(&a, ViewKind::Mixer), ViewKind::Song);
    assert!(text_in(&c, dock(), "Master effects").is_none());

    key(&mut a, &c, ROOT, Key::M, Modifiers::NONE);
    redraw(&mut a, &c);
    assert_eq!(focus::focused(&a), ViewKind::Mixer);
    assert_eq!(front(&a, ViewKind::Mixer), ViewKind::Mixer);
    assert!(text_in(&c, dock(), "Master effects").is_some());
    // F6 moves on, and the mixer, open only while it holds the focus, gives way to the first tab.
    key(&mut a, &c, dock(), Key::F6, Modifiers::NONE);
    redraw(&mut a, &c);
    assert_ne!(focus::focused(&a), ViewKind::Mixer);
    assert_eq!(front(&a, ViewKind::Mixer), ViewKind::Song);
}
