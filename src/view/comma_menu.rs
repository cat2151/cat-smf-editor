use crate::{app::App, store::config::ProgramTarget as Target};
use cat_smf_editor::i18n::t;
use eframe::egui;

#[derive(Default)]
pub struct State {
    pub open: bool,
    /// `,t` was pressed: the overlay lists the program change targets.
    pub(crate) program: bool,
}

pub fn open(app: &mut App) {
    app.comma_menu = State {
        open: true,
        program: false,
    };
}

pub fn shortcuts(app: &mut App, ctx: &egui::Context) {
    crate::view::commands::route(app, ctx);
}

pub(crate) fn swallow(ctx: &egui::Context) {
    ctx.input_mut(|i| {
        i.events
            .retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_)))
    });
}

pub(crate) fn choose(app: &mut App, target: Target) {
    app.config.select_program_target(target);
    app.comma_menu.open = false;
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.comma_menu.open {
        return;
    }
    // A modal, so the keyboard windows above the editor step aside (`recording::window::shown`).
    let modal =
        crate::view::presentation::modal(ctx, egui::Id::unique("settings")).show(ctx, |ui| {
            ui.heading("Settings");
            if app.comma_menu.program {
                let current = app.config.program_target;
                for (target, label, description) in [
                    (Target::Auto, "a: auto", t("settings_program_auto_tooltip")),
                    (
                        Target::Current,
                        "c: current track",
                        t("settings_program_current_tooltip"),
                    ),
                ] {
                    if ui
                        .selectable_label(current == target, label)
                        .on_hover_text(description)
                        .clicked()
                    {
                        choose(app, target);
                    }
                }
            } else {
                let mut auto_save = app
                    .loaded
                    .as_ref()
                    .is_some_and(|loaded| crate::store::auto_save::enabled(&loaded.music));
                if ui
                    .add_enabled(
                        app.loaded.is_some(),
                        egui::Checkbox::new(&mut auto_save, t("settings_auto_save")),
                    )
                    .on_hover_text(t("settings_auto_save_tooltip"))
                    .changed()
                {
                    app.toggle_auto_save();
                }
                ui.separator();
                let mut maximized = app.config.tempo_curve_maximized;
                if ui
                    .checkbox(&mut maximized, t("settings_tempo_curve_maximized"))
                    .on_hover_text(t("settings_tempo_curve_maximized_tooltip"))
                    .changed()
                {
                    app.config.select_tempo_curve_maximized(maximized);
                }
                let mut maximized = app.config.parameter_curve_maximized;
                if ui
                    .checkbox(&mut maximized, t("settings_parameter_curve_maximized"))
                    .changed()
                {
                    app.config.select_parameter_curve_maximized(maximized);
                }
                let mut maximized = app.config.macro_variation_curve_maximized;
                if ui
                    .checkbox(&mut maximized, t("settings_macro_curve_maximized"))
                    .changed()
                {
                    app.config.select_macro_variation_curve_maximized(maximized);
                }
                let mut maximized = app.config.piano_roll_maximized;
                if ui
                    .checkbox(&mut maximized, t("settings_piano_roll_maximized"))
                    .on_hover_text(t("settings_piano_roll_maximized_tooltip"))
                    .changed()
                {
                    app.config.select_piano_roll_maximized(maximized);
                }
                let mut visible = app.config.meta_text_visible;
                if ui
                    .checkbox(&mut visible, t("settings_all_tracks_meta_text"))
                    .on_hover_text(t("settings_meta_text_tooltip"))
                    .changed()
                {
                    app.config.select_meta_text_visible(visible);
                }
                if ui
                    .button(t("settings_program_change_target"))
                    .on_hover_text(t("settings_program_target_tooltip"))
                    .clicked()
                {
                    app.comma_menu.program = true;
                }
                ui.separator();
                let mut mascot = app.mascot.enabled;
                if ui.checkbox(&mut mascot, t("settings_mascot")).changed() {
                    crate::play::mascot::toggle(app);
                }
                let mut analysis = app.analysis.is_open();
                if ui
                    .checkbox(&mut analysis, t("settings_spectrum"))
                    .on_hover_text(t("settings_analysis_tooltip"))
                    .changed()
                {
                    crate::view::analysis::toggle(app);
                }
                if ui
                    .button(t("settings_reset_spectrum_position"))
                    .on_hover_text(t("settings_analysis_reset_tooltip"))
                    .clicked()
                {
                    crate::view::analysis::reset_window(app);
                }
                ui.separator();
                if ui
                    .button(t("settings_voicevox_engine"))
                    .on_hover_text(t("settings_voicevox_engine_tooltip"))
                    .clicked()
                {
                    crate::view::voicevox::open(app);
                }
            }
        });
    if modal.backdrop_response.clicked() {
        app.comma_menu.open = false;
    }
}

#[cfg(test)]
mod tests;
