//! Views sharing one pane as tabs: which one each group shows. The window's tree holds the tab in
//! front, so nothing is remembered across runs and every group starts on its first tab.
use super::{Layout, Node, ViewKind, focus};
use crate::app::App;

fn find(node: &Node, view: ViewKind) -> Option<&[ViewKind]> {
    match node {
        Node::View(_) => None,
        Node::Tabs(views) => views.contains(&view).then_some(views.as_slice()),
        Node::Row(children) | Node::Column(children) => {
            children.iter().find_map(|(child, _)| find(child, view))
        }
    }
}

/// The tabs `view` sits among, if it sits in a group.
pub(crate) fn group(layout: &Layout, view: ViewKind) -> Option<Vec<ViewKind>> {
    std::iter::once(&layout.root)
        .chain(layout.docks.iter().map(|dock| &dock.node))
        .find_map(|node| find(node, view))
        .map(<[ViewKind]>::to_vec)
}

/// The tab in front of `views` in its window's tree.
fn front(a: &App, views: &[ViewKind]) -> ViewKind {
    a.pane_tiles
        .front(a.layout.generation, &focus::written(a), views)
        .unwrap_or(views[0])
}

fn bring(a: &mut App, views: &[ViewKind], view: ViewKind) {
    let written = focus::written(a);
    a.pane_tiles
        .bring(a.layout.generation, &written, views, view);
}

/// The tab `views` shows now.
pub(crate) fn shown(a: &App, views: &[ViewKind]) -> ViewKind {
    fallback(a, views, front(a, views))
}

/// A tab that holds the focus exactly while it is open shows the first tab once it closed.
fn fallback(a: &App, views: &[ViewKind], view: ViewKind) -> ViewKind {
    if view != ViewKind::TrackOverview && focus::OPENED.contains(&view) && !focus::open(a, view) {
        views[0]
    } else {
        view
    }
}

/// `view` sits behind another tab of its group.
pub(crate) fn hidden(a: &App, view: ViewKind) -> bool {
    group(&focus::root(a), view).is_some_and(|views| shown(a, &views) != view)
}

/// The tab to draw this frame. When the focus moved since the window was last drawn, a view of
/// the group that took it, as one opened by its own key does, comes to the front.
pub(crate) fn sync(a: &mut App, views: &[ViewKind], moved: bool) -> ViewKind {
    let mut view = shown(a, views);
    let focused = focus::focused(a);
    if moved && views.contains(&focused) {
        view = focused;
    }
    bring(a, views, view);
    view
}

/// Shows `view` and gives it the focus; a view that takes no focus leaves the focus where it is.
pub(crate) fn select(a: &mut App, views: &[ViewKind], view: ViewKind) {
    bring(a, views, view);
    if !focus::takes_focus(view) {
        return;
    }
    focus::set(a, view);
}

/// A tab the keys can move to: one that holds the focus once shown.
fn reachable(a: &App, view: ViewKind) -> bool {
    focus::takes_focus(view)
        && (matches!(
            view,
            ViewKind::TrackOverview | ViewKind::PianoRoll | ViewKind::TempoCurve | ViewKind::Mixer
        ) || focus::shown(a, view))
}

/// Moves the focused pane's group to its next (or previous) tab, wrapping around and passing
/// over tabs that could not hold the focus.
pub(crate) fn step(a: &mut App, forward: bool) {
    let Some(views) = group(&focus::root(a), focus::focused(a)) else {
        return;
    };
    let n = views.len();
    let current = views
        .iter()
        .position(|v| *v == shown(a, &views))
        .unwrap_or(0);
    for k in 1..n {
        let i = if forward {
            (current + k) % n
        } else {
            (current + n - k) % n
        };
        if reachable(a, views[i]) {
            return select(a, &views, views[i]);
        }
    }
}

/// The focused pane sits among several tabs.
pub(crate) fn switchable(a: &App) -> bool {
    group(&focus::root(a), focus::focused(a)).is_some_and(|views| views.len() > 1)
}

#[cfg(test)]
mod tests;
