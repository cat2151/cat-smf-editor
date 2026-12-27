use crate::app::App;
use cat_smf_editor::i18n::t;
use eframe::egui;

pub(crate) fn viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("context-help")
}

/// Opens help above every other window, leaving the keyboard focus where it is.
pub(crate) fn summon(a: &mut App) {
    if crate::view::dock::focus::placed(a, crate::view::dock::ViewKind::Help) {
        return;
    }
    a.help_open = true;
    a.help.raise = true;
    a.help.flash = Some(std::time::Instant::now());
}

const FLASH: std::time::Duration = std::time::Duration::from_secs(2);

/// Blinks the window frame in two Monokai colors until `FLASH` has passed.
fn flash(a: &mut App, ctx: &egui::Context) {
    let Some(start) = a.help.flash else { return };
    let elapsed = start.elapsed();
    if elapsed >= FLASH {
        a.help.flash = None;
        return;
    }
    let color = if (elapsed.as_millis() / 125) % 2 == 0 {
        egui::Color32::from_rgb(0xf9, 0x26, 0x72)
    } else {
        egui::Color32::from_rgb(0xe6, 0xdb, 0x74)
    };
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("help-flash"),
    ))
    .rect_stroke(
        ctx.content_rect().shrink(4.0),
        0.0_f32,
        egui::Stroke::new(8.0_f32, color),
        egui::StrokeKind::Middle,
    );
    ctx.request_repaint_after_for(std::time::Duration::from_millis(30), egui::ViewportId::ROOT);
}

/// Puts the current native window above every normal window without activating it.
pub(crate) fn lift(ctx: &egui::Context) {
    for level in [egui::WindowLevel::AlwaysOnTop, egui::WindowLevel::Normal] {
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
    }
}

pub(crate) fn restore(a: &mut App) {
    a.help_open = a.config.help_open;
    a.help.geometry = a.config.help_window;
}

fn remember(a: &mut App) {
    let changed = a.config.help_open != a.help_open;
    a.config.help_open = a.help_open;
    a.config.help_window = a.help.geometry;
    // Geometry changes are kept in memory during dragging, and flushed on exit.
    if changed {
        a.config.persist();
    }
}

/// Help placed in a pane always shows there, for the view that last had the focus.
pub(crate) fn pane(a: &mut App, ui: &mut egui::Ui) {
    egui::ScrollArea::both()
        .id_salt("help-pane")
        .show(ui, |ui| super::body(a, ui));
}

pub(crate) fn show(a: &mut App, ctx: &egui::Context) {
    if crate::view::dock::focus::placed(a, crate::view::dock::ViewKind::Help) {
        a.help.builder = None;
        return;
    }
    if !a.help_open {
        remember(a);
        a.help.builder = None;
        return;
    }
    if a.help.geometry.is_some_and(|w| {
        !super::placement::visible(w, ctx.native_pixels_per_point().unwrap_or(1.0))
    }) {
        a.help.geometry = None;
        crate::view::presentation::send_to(
            ctx,
            viewport(),
            egui::ViewportCommand::OuterPosition(ctx.input(|i| {
                i.viewport()
                    .outer_rect
                    .map_or(egui::pos2(40.0, 40.0), |r| r.min + egui::vec2(40.0, 40.0))
            })),
        );
    }
    let geometry = a.help.geometry;
    let builder = a
        .help
        .builder
        .get_or_insert_with(|| {
            let builder = egui::ViewportBuilder::default()
                .with_title(t("help_help"))
                .with_active(false)
                .with_inner_size([620.0, 680.0])
                .with_min_inner_size([240.0, 160.0]);
            match geometry {
                Some([x, y, w, h]) => builder.with_position([x, y]).with_inner_size([w, h]),
                None => builder,
            }
        })
        .clone();
    let _window_span = crate::frame_trace::span("help");
    crate::view::presentation::Native::Help.show(a, ctx, viewport(), builder, |a, ui, class| {
        let ctx = &ui.ctx().clone();
        let _span = crate::frame_trace::span("help/ui");
        if class == egui::ViewportClass::EmbeddedWindow {
            return; // This UI requires a native backend; never replace the editor with help.
        }
        let input = crate::view::modal::begin(a, ctx);
        let close = crate::view::alt_f4::closes(ctx)
            || ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::F1));
        if close {
            a.help_open = false;
        }
        if std::mem::take(&mut a.help.raise) {
            lift(ctx);
        }
        ctx.input(|i| {
            if let (Some(outer), Some(inner)) = (i.viewport().outer_rect, i.viewport().inner_rect) {
                a.help.geometry = Some([outer.min.x, outer.min.y, inner.width(), inner.height()]);
            }
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::both().show(ui, |ui| super::body(a, ui));
        });
        flash(a, ctx);
        crate::view::modal::end(a, ctx, input);
        ctx.request_repaint_after_for(
            std::time::Duration::from_millis(100),
            egui::ViewportId::ROOT,
        );
    });
    remember(a);
}
