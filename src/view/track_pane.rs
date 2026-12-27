use crate::app::App;
use eframe::egui;

mod content;
mod event_list;
mod header;

pub(crate) use header::close_warnings_on_escape;

pub fn show(
    app: &mut App,
    ui: &mut egui::Ui,
    track: usize,
    active: bool,
    browse_patch: &mut bool,
    replace_effect: &mut Option<usize>,
) {
    let name = super::patterns::presentation::name(app, track);
    super::patterns::presentation::frame(app, track).show(ui, |ui| {
        if let Some(name) = &name {
            super::patterns::presentation::label(ui, name);
        }
        event_list::body(app, ui, track, active, browse_patch, replace_effect);
    });
}

/// The track's rows with its map on the right; the map follows the rows' visible ticks.
pub(crate) fn with_map(
    app: &mut App,
    ui: &mut egui::Ui,
    track: usize,
    active: bool,
    browse_patch: &mut bool,
    replace_effect: &mut Option<usize>,
) -> Option<u64> {
    let rect = ui.available_rect_before_wrap();
    let split = rect.right() - crate::view::track_map::WIDTH;
    let rows = egui::Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom()));
    let map = egui::Rect::from_min_max(egui::pos2(split, rect.top()), rect.max);
    let action = (!super::patterns::mode::unprojected(app, track))
        .then(|| {
            crate::view::track_map::show(
                app,
                &mut ui.new_child(egui::UiBuilder::new().max_rect(map)),
                track,
            )
        })
        .flatten();
    let mut tick = None;
    match action {
        Some(super::track_map::Action::Selecting) => app.playback.follow = false,
        Some(super::track_map::Action::Repeat(range)) => {
            crate::play::transport::repeat::start(app, range);
        }
        Some(super::track_map::Action::Go(target)) => tick = Some(target),
        None => {}
    }
    show(
        app,
        &mut ui.new_child(egui::UiBuilder::new().max_rect(rows).layout(*ui.layout())),
        track,
        active,
        browse_patch,
        replace_effect,
    );
    ui.advance_cursor_after_rect(rect);
    tick
}

#[cfg(test)]
mod tests;
