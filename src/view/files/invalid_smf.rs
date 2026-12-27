use crate::app::App;
use cat_smf_editor::i18n::t;
use eframe::egui;

/// Owns input through the dismissal frame, including when another overlay is open.
pub(crate) fn show(app: &mut App, ctx: &egui::Context) -> bool {
    let owned = app.invalid_smf_name.is_some();
    if !owned {
        return false;
    }
    crate::view::commands::route(app, ctx);
    let Some(name) = &app.invalid_smf_name else {
        return owned;
    };
    let mut close = false;
    crate::view::presentation::modal(ctx, egui::Id::unique("invalid-smf")).show(ctx, |ui| {
        ui.set_max_width(480.0);
        ui.strong(name);
        ui.label(t("file_invalid_smf"));
        close |= ui.button(t("file_invalid_smf_close")).clicked();
    });
    super::super::comma_menu::swallow(ctx);
    if close {
        app.invalid_smf_name = None;
        app.load_error = None;
    }
    true
}
