//! Placement of the curve overlay, with separate floating and maximized geometry.
use eframe::egui;

pub(super) fn window(ctx: &egui::Context, maximized: bool) -> egui::Window<'static> {
    if crate::view::command_input::preview_active(ctx) {
        return crate::view::command_input::preview_window(ctx, "Tempo curve");
    }
    let window = crate::view::presentation::window(
        ctx,
        crate::view::commands::Screen::Timeline,
        egui::Id::unique(if maximized {
            "tempo-curve-maximized"
        } else {
            "Tempo curve"
        }),
        "Tempo curve",
    )
    .collapsible(false);
    if maximized {
        window
            .title_bar(false)
            .frame(egui::Frame::NONE.fill(ctx.global_style().visuals.window_fill()))
            .fixed_rect(ctx.content_rect())
    } else {
        window.default_size([900.0, 480.0]).min_height(180.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximized_window_fills_the_viewport_after_each_resize() {
        let ctx = egui::Context::default();
        for size in [egui::vec2(1500.0, 900.0), egui::vec2(1100.0, 700.0)] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            for _ in 0..3 {
                let _ = crate::egui_frame::headless(ctx.run_pass(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        let shown = window(ctx, true)
                            .show(ctx, |ui| {
                                ui.allocate_space(ui.available_size());
                            })
                            .unwrap();
                        assert_eq!(shown.response.rect, screen);
                    },
                ));
            }
        }
    }
}
