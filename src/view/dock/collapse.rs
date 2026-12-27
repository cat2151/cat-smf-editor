//! Panes folded to one line, or one column inside a row. Nothing is remembered across runs.
use super::{Axis, Layout, Node, ViewKind, focus};
use crate::app::App;
use eframe::egui;

/// Folded panes, each named by its first view; a view sits once in a layout, so the name is
/// unique. Names whose view left the layout simply match nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Collapsed(Vec<ViewKind>);

impl Collapsed {
    pub(crate) fn contains(&self, pane: &Node) -> bool {
        first(pane).is_some_and(|view| self.0.contains(&view))
    }

    pub(crate) fn toggle(&mut self, pane: &Node) {
        let Some(view) = first(pane) else { return };
        if let Some(i) = self.0.iter().position(|v| *v == view) {
            self.0.remove(i);
        } else {
            self.0.push(view);
        }
    }
}

fn first(pane: &Node) -> Option<ViewKind> {
    pane.views().first().copied()
}

/// The panes of a window holding several of them get a toggle; a lone pane never folds. A tab
/// group is one pane.
pub(crate) fn foldable(node: &Node) -> bool {
    panes(node).len() > 1
}

/// The panes of `node` in focus order: its views and tab groups.
pub(crate) fn panes(node: &Node) -> Vec<&Node> {
    match node {
        Node::View(_) | Node::Tabs(_) => vec![node],
        Node::Row(children) | Node::Column(children) => children
            .iter()
            .flat_map(|(child, _)| panes(child))
            .collect(),
    }
}

/// The pane `view` sits in: its tab group, or the view alone.
fn pane(layout: &Layout, view: ViewKind) -> Node {
    super::tabs::group(layout, view).map_or(Node::View(view), Node::Tabs)
}

fn shares(layout: &Layout, view: ViewKind) -> bool {
    layout
        .host_of(view)
        .is_some_and(|host| foldable(layout.node(host)))
}

/// `view`'s pane is folded; every tab of a group folds with it.
pub(crate) fn folded(a: &App, view: ViewKind) -> bool {
    let layout = focus::root(a);
    a.pane_collapse.contains(&pane(&layout, view)) && shares(&layout, view)
}

/// Folds or opens `view`'s pane, a whole tab group at once. Folding the focused pane hands the
/// focus on as F6 does, or to the event list when no other pane of its window can take it.
pub(crate) fn toggle(a: &mut App, view: ViewKind) {
    let pane = pane(&focus::root(a), view);
    let views = pane.views();
    if !folded(a, view) && views.contains(&focus::focused(a)) {
        focus::step(a, true);
        if views.contains(&focus::focused(a)) {
            focus::set(a, ViewKind::EventList);
        }
    }
    a.pane_collapse.toggle(&pane);
}

/// Opens `view`'s pane if it is folded.
pub(crate) fn unfold(a: &mut App, view: ViewKind) {
    if folded(a, view) {
        let pane = pane(&focus::root(a), view);
        a.pane_collapse.toggle(&pane);
    }
}

/// The toggle's size.
pub(crate) fn thickness(ui: &egui::Ui) -> f32 {
    ui.spacing().interact_size.y
}

/// The side a pane folds toward. Inside a row the open panes share the freed width, so the last
/// pane narrows toward the window's right edge and the others toward their left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Top,
    Left,
    Right,
}

impl Side {
    /// The side of child `index` among `count` laid out along `axis`.
    pub(crate) fn of(axis: Axis, index: usize, count: usize) -> Self {
        match axis {
            Axis::Column => Self::Top,
            Axis::Row if index + 1 == count => Self::Right,
            Axis::Row => Self::Left,
        }
    }
}

/// Draws folded `view` in `strip`, a line folded toward the top or a column folded toward a
/// side: the toggle and the view's name, rotated in a column. `true` when clicked anywhere.
pub(crate) fn strip(
    ui: &mut egui::Ui,
    strip: egui::Rect,
    view: ViewKind,
    side: Side,
    fill: egui::Color32,
) -> bool {
    ui.painter().rect_filled(strip, 0.0, fill);
    let response = ui.interact(
        strip,
        ui.scope_id().with("folded-strip"),
        egui::Sense::click(),
    );
    // Where an open pane's toggle sits on its tab bar.
    let bar = strip.width().min(strip.height());
    let size = thickness(ui).min(bar);
    let inset = (bar - size) / 2.0;
    let corner = if side == Side::Top {
        egui::vec2(0.0, inset)
    } else {
        egui::Vec2::splat(inset)
    };
    let button = egui::Rect::from_min_size(strip.min + corner, egui::vec2(size, size));
    paint_chevron(ui, angle(false, side), button, &response);
    let response = if side == Side::Top {
        ui.painter_at(strip).text(
            egui::pos2(button.right() + 4.0, strip.center().y),
            egui::Align2::LEFT_CENTER,
            view.name(),
            egui::TextStyle::Button.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        response.on_hover_text(hint(false))
    } else {
        paint_side_title(ui, strip, button.bottom(), view.name());
        response.on_hover_text(format!("{}\n{}", view.name(), hint(false)))
    };
    response.clicked()
}

/// The toggle of an open pane, which folds toward `side`. `true` when clicked.
pub(crate) fn bar_toggle(ui: &mut egui::Ui, side: Side) -> egui::Response {
    let size = thickness(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    paint_chevron(ui, angle(true, side), rect, &response);
    response.on_hover_text(hint(true))
}

fn paint_side_title(ui: &egui::Ui, strip: egui::Rect, button_bottom: f32, title: &str) {
    let padding = 4.0;
    let top = button_bottom + padding;
    let length = strip.bottom() - top - padding;
    if length <= 0.0 {
        return;
    }
    let painter = ui.painter_at(strip);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let mut job = egui::text::LayoutJob::simple_singleline(title.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(length);
    let galley = painter.layout_job(job);
    let pos = egui::pos2(strip.center().x + galley.size().y * 0.5, top);
    painter.add(
        egui::epaint::TextShape::new(pos, galley, color).with_angle(std::f32::consts::FRAC_PI_2),
    );
}

fn hint(open: bool) -> &'static str {
    cat_smf_editor::i18n::t(if open { "pane_fold" } else { "pane_unfold" })
}

/// The chevron points the way the pane goes: down and right inside a column as in a tree view,
/// toward `side` and back inside a row.
fn angle(open: bool, side: Side) -> f32 {
    use std::f32::consts::TAU;
    match (open, side) {
        (true, Side::Top) => 0.0,
        (true, Side::Left) | (false, Side::Right) => TAU / 4.0,
        (false, Side::Top) | (true, Side::Right) | (false, Side::Left) => -TAU / 4.0,
    }
}

/// Thicker than egui's own strokes, so the chevron stands apart from a checkbox's tick.
pub(crate) const CHEVRON_WIDTH: f32 = 1.75;

/// An open stroked chevron pointing down at `angle` zero, unlike the filled triangle of play.
fn paint_chevron(ui: &egui::Ui, angle: f32, rect: egui::Rect, response: &egui::Response) {
    let visuals = ui.style().interact(response);
    let half = rect.height() * 0.2 + visuals.expansion;
    let center = rect.center();
    let rotation = egui::emath::Rot2::from_angle(angle);
    let points = [
        egui::vec2(-half, -half * 0.5),
        egui::vec2(0.0, half * 0.5),
        egui::vec2(half, -half * 0.5),
    ]
    .map(|v| center + rotation * v)
    .to_vec();
    ui.painter().add(egui::Shape::line(
        points,
        egui::Stroke::new(CHEVRON_WIDTH, visuals.fg_stroke.color),
    ));
}

#[cfg(test)]
mod tests;
