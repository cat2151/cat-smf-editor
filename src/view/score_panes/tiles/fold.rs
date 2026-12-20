//! Folded panes on the tree: each pane's side, and the lengths that leave a folded pane one tab
//! bar thick while the open panes beside it share the rest.
use crate::view::dock::collapse::Side;
use crate::view::dock::{Axis, ViewKind};
use eframe::egui;
use egui_tiles::{Container, Linear, LinearDir, Shares, Tile, TileId, Tiles, Tree};

/// A pane: tabs whose shown tab is a view.
pub(super) struct Pane {
    pub tile: TileId,
    /// The tab in front.
    pub active: TileId,
    pub view: ViewKind,
    pub side: Side,
    pub folded: bool,
}

/// The panes of the tree, each folded when `folded` says so of its shown view.
pub(super) fn panes(tree: &Tree<ViewKind>, folded: impl Fn(ViewKind) -> bool) -> Vec<Pane> {
    let mut found = Vec::new();
    if let Some(root) = tree.root() {
        visit(&tree.tiles, root, Side::Top, &mut found);
    }
    for pane in &mut found {
        pane.folded = folded(pane.view);
    }
    found
}

fn visit(tiles: &Tiles<ViewKind>, tile: TileId, side: Side, found: &mut Vec<Pane>) {
    match tiles.get_container(tile) {
        Some(Container::Tabs(tabs)) => {
            let Some(active) = tabs.next_active(tiles) else {
                return;
            };
            match tiles.get_pane(&active) {
                Some(view) => found.push(Pane {
                    tile,
                    active,
                    view: *view,
                    side,
                    folded: false,
                }),
                None => visit(tiles, active, Side::Top, found),
            }
        }
        Some(Container::Linear(linear)) => {
            let children = visible(tiles, linear);
            let axis = axis(linear.dir);
            for (index, child) in children.iter().enumerate() {
                visit(tiles, *child, Side::of(axis, index, children.len()), found);
            }
        }
        Some(Container::Grid(grid)) => {
            for child in grid.children() {
                visit(tiles, *child, Side::Top, found);
            }
        }
        None => {}
    }
}

fn axis(dir: LinearDir) -> Axis {
    match dir {
        LinearDir::Horizontal => Axis::Row,
        LinearDir::Vertical => Axis::Column,
    }
}

fn visible(tiles: &Tiles<ViewKind>, linear: &Linear) -> Vec<TileId> {
    linear
        .children
        .iter()
        .copied()
        .filter(|id| tiles.is_visible_in_layout(*id))
        .collect()
}

/// The shares of the splits holding a folded pane, as they were before this frame's lengths.
pub(super) struct Saved(Vec<(TileId, Shares)>);

impl Saved {
    /// The splits whose borders do not move this frame.
    pub fn fixed(&self) -> Vec<TileId> {
        self.0.iter().map(|(id, _)| *id).collect()
    }
}

/// Sets each split holding a folded pane to lengths in points for this frame: `bar` for every
/// folded pane, the rest shared by the open ones. The tree lays out in `size`, `gap` apart.
pub(super) fn apply(
    tree: &mut Tree<ViewKind>,
    folded: &[TileId],
    size: egui::Vec2,
    bar: f32,
    gap: f32,
) -> Saved {
    let mut saved = Saved(Vec::new());
    if let Some(root) = tree.root().filter(|_| !folded.is_empty()) {
        fit(&mut tree.tiles, folded, root, size, bar, gap, &mut saved);
    }
    saved
}

fn fit(
    tiles: &mut Tiles<ViewKind>,
    folded: &[TileId],
    tile: TileId,
    mut size: egui::Vec2,
    bar: f32,
    gap: f32,
    saved: &mut Saved,
) {
    match tiles.get_container(tile) {
        Some(Container::Linear(linear)) => {
            let children = visible(tiles, linear);
            let along = usize::from(linear.dir == LinearDir::Vertical);
            let free = (size[along] - gap * children.len().saturating_sub(1) as f32).max(0.0);
            let lengths = if children.iter().any(|id| folded.contains(id)) {
                let lengths = lengths(&linear.shares, &children, folded, free, bar);
                saved.0.push((tile, linear.shares.clone()));
                if let Some(Tile::Container(Container::Linear(linear))) = tiles.get_mut(tile) {
                    for (id, length) in children.iter().zip(&lengths) {
                        linear.shares.set_share(*id, *length);
                    }
                }
                lengths
            } else {
                linear.shares.split(&children, free)
            };
            for (child, length) in children.into_iter().zip(lengths) {
                size[along] = length;
                fit(tiles, folded, child, size, bar, gap, saved);
            }
        }
        Some(Container::Tabs(tabs)) => {
            if let Some(child) = tabs.next_active(tiles).filter(|_| !folded.contains(&tile)) {
                size.y = (size.y - bar).max(0.0);
                fit(tiles, folded, child, size, bar, gap, saved);
            }
        }
        Some(Container::Grid(_)) | None => {}
    }
}

/// `bar` for each folded child, the rest shared by the open ones. With every child folded the
/// last one takes what is left, since the split fills its rect; it still draws only `bar` thick.
fn lengths(
    shares: &Shares,
    children: &[TileId],
    folded: &[TileId],
    free: f32,
    bar: f32,
) -> Vec<f32> {
    let open: Vec<TileId> = children
        .iter()
        .copied()
        .filter(|id| !folded.contains(id))
        .collect();
    let folds = children.len() - open.len();
    let fixed = bar.min(free / folds as f32);
    let rest = (free - fixed * folds as f32).max(0.0);
    let mut open_lengths = shares.split(&open, rest).into_iter();
    let mut lengths: Vec<f32> = children
        .iter()
        .map(|id| {
            if folded.contains(id) {
                fixed
            } else {
                open_lengths.next().unwrap_or_default()
            }
        })
        .collect();
    if let Some(last) = lengths.last_mut().filter(|_| open.is_empty()) {
        *last += rest;
    }
    lengths
}

/// Puts back the shares `apply` replaced. A drop onto a child during the frame may have wrapped
/// it in a new split; the wrapper takes the child's share, as `egui_tiles` does on a drop.
pub(super) fn restore(tree: &mut Tree<ViewKind>, saved: Saved) {
    for (id, mut shares) in saved.0 {
        if let Some(Container::Linear(linear)) = tree.tiles.get_container(id) {
            for child in &linear.children {
                let old = tree.tiles.get_container(*child).and_then(|wrapper| {
                    wrapper.children().find(|old| {
                        !linear.children.contains(old) && shares.iter().any(|(key, _)| key == *old)
                    })
                });
                if let Some(old) = old {
                    shares.replace_with(*old, *child);
                }
            }
        }
        if let Some(Tile::Container(Container::Linear(linear))) = tree.tiles.get_mut(id) {
            linear.shares = shares;
        }
    }
}
