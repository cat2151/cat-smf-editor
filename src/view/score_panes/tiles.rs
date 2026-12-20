//! A window's panes as `egui_tiles`: dragging a pane's tab splits, moves or joins it to
//! other tabs, and dragging a border resizes the panes beside it.
use super::Leaf;
use crate::app::App;
use crate::view::dock::{self, Host, ViewKind, collapse, focus, tabs};
use eframe::egui;
use egui_tiles::{Behavior, SimplificationOptions, Tile, TileId, Tiles, Tree, UiResponse};

mod fold;

#[cfg(test)]
mod tests;

/// The panes of the window `host`.
pub(super) fn show(app: &mut App, ui: &mut egui::Ui, host: Host, leaf: &mut Leaf) {
    // A Views preview shows the layout of the mode it previews and leaves the arrangement alone.
    let preview = host == Host::Root && crate::view::command_input::preview_active(ui.ctx());
    let mut tree = if preview {
        dock::tiles::from_node(egui::Id::unique("preview-panes"), &focus::root(app).root)
    } else {
        let node = focus::written(app).node(host).clone();
        let generation = app.layout.generation;
        app.pane_tiles.held_mut(host).take(generation, &node)
    };
    tree.simplify(&simplification());
    show_tabs(app, &mut tree, (!preview).then_some(host));
    let drawn_fronts = dock::tiles::fronts(&tree);
    let panes = fold::panes(&tree, |view| leaf.foldable && collapse::folded(app, view));
    let folded: Vec<TileId> = panes.iter().filter(|p| p.folded).map(|p| p.tile).collect();
    let mut behavior = Panes {
        lone: views(&tree).len() == 1,
        app,
        leaf,
        panes,
        fixed: Vec::new(),
        drawn: Vec::new(),
        clicked: None,
        fold: None,
        header: None,
    };
    let saved = fold::apply(
        &mut tree,
        &folded,
        ui.available_size(),
        behavior.tab_bar_height(ui.style()),
        behavior.gap_width(ui.style()),
    );
    behavior.fixed = saved.fixed();
    tree.ui(&mut behavior, ui);
    fold::restore(&mut tree, saved);
    let Panes {
        app,
        drawn,
        clicked,
        fold,
        header,
        ..
    } = behavior;
    let ctx = ui.ctx().clone();
    for view in views(&tree).into_iter().filter(|v| !drawn.contains(v)) {
        dock::window::suspend(app, &ctx, view);
    }
    if !preview {
        app.pane_tiles.held_mut(host).put(tree, &drawn_fronts);
    }
    if let Some(view) = fold {
        collapse::toggle(app, view);
    } else if let Some(view) = clicked {
        select(app, view);
    } else if let Some(view) = header.filter(|view| focus::takes_focus(*view)) {
        focus::set(app, view);
    }
}

fn simplification() -> SimplificationOptions {
    SimplificationOptions {
        all_panes_must_have_tabs: true,
        ..Default::default()
    }
}

/// Every view of the tree.
fn views(tree: &Tree<ViewKind>) -> Vec<ViewKind> {
    tree.tiles
        .tiles()
        .filter_map(|tile| match tile {
            Tile::Pane(view) => Some(*view),
            Tile::Container(_) => None,
        })
        .collect()
}

/// Brings each group's shown tab to the front, the one the focus and the keys chose. A tree of
/// `host` also keeps it there; a preview's tree only shows it.
fn show_tabs(app: &mut App, tree: &mut Tree<ViewKind>, host: Option<Host>) {
    let focused = focus::focused(app);
    let moved = host.is_some_and(|host| {
        let held = app.pane_tiles.held_mut(host);
        let moved = held.seen != Some(focused);
        held.seen = Some(focused);
        moved
    });
    for group in dock::tiles::groups(tree) {
        let views = group.views();
        let shown = if host.is_some() {
            tabs::sync(app, &views, moved)
        } else {
            tabs::shown(app, &views)
        };
        group.bring(tree, shown);
    }
}

/// A click on the tab of `view`: shows it and gives it the focus, opening its folded pane.
fn select(app: &mut App, view: ViewKind) {
    if collapse::folded(app, view) && !focus::takes_focus(view) {
        return collapse::toggle(app, view);
    }
    let views = tabs::group(&focus::root(app), view).unwrap_or_else(|| vec![view]);
    tabs::select(app, &views, view);
}

struct Panes<'a, 'b> {
    app: &'a mut App,
    leaf: &'a mut Leaf<'b>,
    /// A lone pane has nowhere to be dragged to, so it shows no tab bar.
    lone: bool,
    panes: Vec<fold::Pane>,
    /// Splits holding a folded pane, whose borders stay put.
    fixed: Vec<TileId>,
    drawn: Vec<ViewKind>,
    clicked: Option<ViewKind>,
    fold: Option<ViewKind>,
    /// The shown view of the tab bar pressed outside its toggle.
    header: Option<ViewKind>,
}

impl Panes<'_, '_> {
    fn pane(&self, tile: TileId) -> Option<&fold::Pane> {
        self.panes.iter().find(|pane| pane.tile == tile)
    }

    /// Draws `view` folded when its pane is; `true` then.
    fn folded(&mut self, ui: &mut egui::Ui, tile: TileId, view: ViewKind) -> bool {
        let Some(side) = self
            .panes
            .iter()
            .find(|pane| pane.active == tile && pane.folded)
            .map(|pane| pane.side)
        else {
            return false;
        };
        let bar = self.tab_bar_height(ui.style());
        let mut strip = ui.max_rect();
        match side {
            collapse::Side::Top => strip.set_height(strip.height().min(bar)),
            collapse::Side::Left | collapse::Side::Right => {
                strip.set_width(strip.width().min(bar));
            }
        }
        let fill = self.tab_bar_color(ui.visuals());
        if collapse::strip(ui, strip, view, side, fill) {
            self.fold = Some(view);
        }
        true
    }
}

impl Behavior<ViewKind> for Panes<'_, '_> {
    fn pane_ui(&mut self, ui: &mut egui::Ui, tile: TileId, view: &mut ViewKind) -> UiResponse {
        let view = *view;
        if self.folded(ui, tile, view) {
            return UiResponse::None;
        }
        self.drawn.push(view);
        let rect = ui.max_rect();
        // The focus frame encloses the tab bar too.
        let mut frame = rect;
        if !self.lone {
            frame.min.y -= self.tab_bar_height(ui.style());
        }
        let mut body = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down_justified(egui::Align::LEFT)),
        );
        body.set_width(rect.width());
        super::view(self.app, &mut body, view, self.leaf, frame);
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, view: &ViewKind) -> egui::WidgetText {
        view.name().into()
    }

    fn is_tab_closable(&self, _: &Tiles<ViewKind>, _: TileId) -> bool {
        false
    }

    fn on_tab_button(
        &mut self,
        tiles: &mut Tiles<ViewKind>,
        tile: TileId,
        response: egui::Response,
    ) -> egui::Response {
        if response.clicked()
            && let Some(view) = tiles.get_pane(&tile)
        {
            self.clicked = Some(*view);
        }
        response
    }

    /// The fold toggle, and a press elsewhere on the bar focusing the shown tab.
    fn tab_bar_left_ui(
        &mut self,
        tiles: &Tiles<ViewKind>,
        ui: &mut egui::Ui,
        tile: TileId,
        _: &egui_tiles::Tabs,
    ) {
        let Some((view, side)) = self.pane(tile).map(|pane| (pane.view, pane.side)) else {
            return;
        };
        let toggle = self.leaf.foldable.then(|| collapse::bar_toggle(ui, side));
        if toggle.as_ref().is_some_and(egui::Response::clicked) {
            self.fold = Some(view);
        }
        let Some(mut bar) = tiles.rect(tile) else {
            return;
        };
        bar.set_height(self.tab_bar_height(ui.style()));
        let pressed = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|pos| {
                    bar.contains(pos) && !toggle.as_ref().is_some_and(|t| t.rect.contains(pos))
                })
        });
        if pressed && ui.is_enabled() {
            self.header = Some(view);
        }
    }

    /// Panes stand as far apart as widgets do.
    fn gap_width(&self, style: &egui::Style) -> f32 {
        style.spacing.item_spacing.x
    }

    fn is_tab_bar_visible(&self, tile: TileId, _: &egui_tiles::Tabs) -> bool {
        !self.lone && !self.pane(tile).is_some_and(|pane| pane.folded)
    }

    fn is_container_resizable(&self, _: &Tiles<ViewKind>, tile: TileId) -> bool {
        !self.fixed.contains(&tile)
    }

    fn simplification_options(&self) -> SimplificationOptions {
        simplification()
    }

    /// The dragged pane is drawn once, where it is; a second copy would share its widget ids.
    fn preview_dragged_panes(&self) -> bool {
        false
    }

    /// The keys of the focused pane switch its tabs.
    fn cycle_tabs_with_keyboard(&self) -> bool {
        false
    }
}
