//! Spectrum and Lissajous of the output, in a window of its own so the layer
//! overlay and the mixer stay usable beside it.
use crate::app::App;
use crate::play::analysis::Worker;
use cat_smf_editor::{correlation_ui, lissajous, lissajous_ui, spectrum, spectrum_ui};
use eframe::egui;
use std::time::Duration;

#[cfg(windows)]
pub(crate) mod owner;
#[cfg(test)]
mod pane_tests;

/// Unique among the editor's windows; the owner is found by it.
const TITLE: &str = "Spectrum";

#[derive(Default)]
pub struct State {
    /// Running exactly while the window is open.
    worker: Option<Worker>,
    /// Outer position and inner size, saved on closing and on exit; saving every
    /// move would rewrite the status file throughout a drag.
    seen: Option<[f32; 4]>,
    /// Each opening creates a new OS window, which needs its owner again.
    owned: bool,
    /// Bumped to replace the OS window by one the system places afresh.
    placement: u64,
}

impl State {
    pub fn is_open(&self) -> bool {
        self.worker.is_some()
    }
    pub(crate) fn viewport(&self) -> egui::ViewportId {
        viewport(self.placement)
    }
}

pub fn toggle(app: &mut App) {
    let state = &mut app.analysis;
    if state.worker.take().is_some() {
        if let Some(window) = state.seen.take() {
            app.config.select_analysis_window(window);
        }
    } else {
        state.worker = Some(Worker::start());
        state.owned = false;
    }
    app.config.select_analysis_open(app.analysis.is_open());
}

/// Reopens the window left open last time. The editor owns it, so it would
/// cover the missing-file dialog; that dialog reopens it on its way out.
pub fn restore(app: &mut App) {
    if app.config.analysis_open && !app.analysis.is_open() && app.missing_last_mid.is_none() {
        toggle(app);
    }
}

/// For a window that ended up off every screen.
pub fn reset_window(app: &mut App) {
    app.config.forget_analysis_window();
    let state = &mut app.analysis;
    state.seen = None;
    state.placement += 1;
    state.owned = false;
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if crate::view::dock::focus::placed(app, crate::view::dock::ViewKind::Analysis) {
        // Taking the pane out of the layout opens a new OS window, which needs its owner again.
        app.analysis.owned = false;
        return;
    }
    let Some(worker) = &app.analysis.worker else {
        return;
    };
    let (spectrum, lissajous) = (worker.spectrum(), worker.lissajous());
    let (editor_focused, exiting) = ctx.input(|i| {
        let viewport = i.viewport();
        (
            viewport.focused.unwrap_or(false),
            viewport.close_requested(),
        )
    });
    // Opening must leave the keyboard with the editor and its overlays.
    let mut builder = egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_active(false)
        .with_inner_size([760.0, 260.0]);
    if let Some([x, y, width, height]) = app.config.analysis_window {
        builder = builder
            .with_position([x, y])
            .with_inner_size([width, height]);
    }
    let mut close = false;
    let window_span = crate::frame_trace::span("analysis");
    super::presentation::Native::Analysis.show(
        app,
        ctx,
        viewport(app.analysis.placement),
        builder,
        |app, ui, _class| {
            let ctx = &ui.ctx().clone();
            let _span = crate::frame_trace::span("analysis/ui");
            let palette_input = crate::view::modal::begin(app, ctx);
            crate::view::commands::route(app, ctx);
            let (outer, inner) = ctx.input(|i| {
                let viewport = i.viewport();
                (viewport.outer_rect, viewport.inner_rect)
            });
            close = crate::view::alt_f4::closes(ctx);
            if let (Some(outer), Some(inner)) = (outer, inner) {
                app.analysis.seen = Some([outer.min.x, outer.min.y, inner.width(), inner.height()]);
            }
            egui::CentralPanel::default().show(ui, |ui| {
                body(ui, spectrum.as_deref(), lissajous.as_deref());
            });
            crate::view::modal::end(app, ctx, palette_input);
            repaint(app, ctx);
        },
    );
    drop(window_span);
    let state = &mut app.analysis;
    // The editor is the foreground window while it has focus.
    #[cfg(windows)]
    if !state.owned && editor_focused {
        state.owned = owner::adopt(TITLE);
    }
    if close {
        toggle(app);
    } else if exiting && let Some(window) = state.seen {
        app.config.select_analysis_window(window);
    }
}

/// Native owned windows sit above every egui layer. Use the same input owner as
/// command routing, so every modal (including future ones) gets an unobscured root.
#[cfg(test)]
pub(crate) fn companion_visible(app: &App, ctx: &egui::Context) -> bool {
    super::presentation::companions_visible(app, ctx)
}

/// Draws the analysis as a pane, empty while the analysis is closed.
pub(crate) fn pane(app: &App, ui: &mut egui::Ui) {
    let Some(worker) = &app.analysis.worker else {
        return;
    };
    body(
        ui,
        worker.spectrum().as_deref(),
        worker.lissajous().as_deref(),
    );
    repaint(app, ui.ctx());
}

/// A child viewport is painted by the root update, which must keep running. Resting
/// streams feed only silence, so the frame that saw them rest leaves the last picture.
fn repaint(app: &App, ctx: &egui::Context) {
    if app.audition.idle() {
        return;
    }
    ctx.request_repaint_after_for(Duration::from_millis(50), egui::ViewportId::ROOT);
    ctx.request_repaint_after(Duration::from_millis(50));
}

pub(crate) fn viewport(placement: u64) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(("output-analysis", placement))
}

/// Spectrum on the left; the square Lissajous and its correlation bar on the right.
fn body(
    ui: &mut egui::Ui,
    spectrum: Option<&spectrum::Display>,
    lissajous: Option<&lissajous::Display>,
) {
    const CORRELATION_HEIGHT: f32 = 28.0;
    let spacing = ui.spacing().item_spacing;
    let height = ui.available_height();
    let side = (height - CORRELATION_HEIGHT - spacing.y).max(0.0);
    ui.horizontal_top(|ui| {
        let width = (ui.available_width() - side - spacing.x).max(0.0);
        ui.allocate_ui(egui::vec2(width, height), |ui| {
            spectrum_ui::panel(ui, spectrum, true, height, false);
        });
        ui.allocate_ui(egui::vec2(side, height), |ui| {
            ui.vertical(|ui| {
                lissajous_ui::panel(ui, lissajous, true, side, false);
                correlation_ui::panel(ui, lissajous.and_then(|f| f.correlation), false);
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auxiliary_window_yields_to_all_root_dialog_owners_and_palette_arguments() {
        let mut app = crate::view::palette::tests::app();
        let ctx = egui::Context::default();
        assert!(companion_visible(&app, &ctx));
        app.mml_input.open = true;
        assert!(!companion_visible(&app, &ctx));
        app.mml_input.open = false;
        app.help_open = true;
        assert!(companion_visible(&app, &ctx));
        app.help_open = false;
        crate::view::palette::tests::open(&mut app, &ctx);
        assert!(!companion_visible(&app, &ctx));
        crate::view::palette::tests::choose(&mut app, &ctx, "scene.create");
        crate::view::palette::tests::press(&mut app, &ctx, egui::Key::Enter);
        assert!(!companion_visible(&app, &ctx));
    }
}

#[cfg(test)]
mod command_input_tests {
    use super::*;
    #[test]
    fn independent_command_input_hides_native_companions() {
        let mut a = crate::view::palette::tests::app();
        let c = egui::Context::default();
        let request =
            crate::view::commands::Request::new(&a, crate::view::commands::Operation::Views);
        crate::view::commands::submit(&mut a, &c, request).unwrap();
        assert!(!companion_visible(&a, &c));
    }
}
