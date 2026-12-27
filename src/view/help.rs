use crate::app::App;
use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32, RichText};

pub fn shortcuts(app: &mut App, ctx: &egui::Context) {
    crate::view::commands::route(app, ctx);
}

/// 機能ごとのキー。色は row.rs / pitch_keyboard.rs と同じ Monokai から、ACTIVE_PANE の orange を避けて選ぶ。
/// dialog・履歴などその場にキーが表示される操作は載せない。
fn event_list(ui: &mut egui::Ui) {
    key_groups(
        ui,
        &[
            (
                Color32::from_rgb(0xe6, 0xdb, 0x74),
                &[
                    ("Ctrl+,", t("help_settings_menu")),
                    ("Ctrl+O / Ctrl+P", t("help_open_or_recent")),
                    ("Ctrl+N", t("help_new_smf")),
                    ("Ctrl+Shift+N", t("help_add_track")),
                    ("Ctrl+S", t("help_save")),
                    ("Ctrl+Z", t("help_undo")),
                    ("V", "Notes / Raw"),
                    ("i / e / .", t("help_mml_edit_repeat")),
                    ("r", t("help_roll_curve_drums")),
                    ("Shift+D", "Drum sequencer"),
                    ("Shift+R", "Virtual MIDI keyboard"),
                    (t("help_left_drag"), "A-B repeat"),
                    ("s", t("help_select_or_range_menu")),
                ],
            ),
            (
                Color32::from_rgb(0xae, 0x81, 0xff),
                &[("w", t("help_two_column_menu"))],
            ),
            (
                Color32::from_rgb(0x66, 0xd9, 0xef),
                &[
                    ("g", t("help_go_menu")),
                    ("j k / PageDown PageUp", t("help_row_or_ten_rows")),
                    ("l h / J K", t("help_measure_or_beat")),
                    ("Ctrl+→ ←", t("help_next_previous_track")),
                    ("F2", t("help_rename_track")),
                    ("Home / End", t("help_track_start_end")),
                    ("F6 / Shift+F6", t("help_next_previous_pane")),
                    ("Ctrl+F6", t("help_collapse_pane")),
                    ("Ctrl+PageDown / PageUp", t("help_next_previous_tab")),
                ],
            ),
            (
                Color32::from_rgb(0xa6, 0xe2, 0x2e),
                &[
                    ("p / Space", t("help_play_menu_or_replay")),
                    ("Shift+Space", t("help_stop_playback")),
                    ("F", t("help_follow_playback")),
                ],
            ),
            (
                Color32::from_rgb(0xf9, 0x26, 0x72),
                &[
                    ("M", t("help_mixer")),
                    ("T / Shift+t", t("help_instrument_or_layers")),
                    ("X", t("help_effects")),
                    ("Ctrl+, → f", "Spectrum / Lissajous"),
                ],
            ),
        ],
    );
}

pub(super) fn key_groups(ui: &mut egui::Ui, groups: &[(Color32, &[(&str, &str)])]) {
    for (i, (color, keys)) in groups.iter().enumerate() {
        if i > 0 {
            ui.end_row();
        }
        for (key, word) in *keys {
            ui.label(RichText::new(*key).monospace().color(*color));
            ui.label(*word);
            ui.end_row();
        }
    }
}

pub(super) fn close_guide(ui: &mut egui::Ui) {
    ui.separator();
    egui::Grid::new("common-help-keys").show(ui, |ui| {
        key_groups(
            ui,
            &[(
                Color32::from_rgb(0xe6, 0xdb, 0x74),
                &[("Ctrl+Shift+P", t("help_command_palette"))],
            )],
        );
    });
    if windowed(ui) {
        ui.weak(t("help_escape_closes"));
    }
}

/// Whether help is drawn in its own window; a help pane has nothing to close.
pub(crate) fn windowed(ui: &egui::Ui) -> bool {
    ui.ctx().viewport_id() == viewport()
}

pub(crate) fn view_rows(ui: &mut egui::Ui) {
    key_groups(
        ui,
        &[(
            Color32::from_rgb(0x66, 0xd9, 0xef),
            &[
                ("j k", t("help_select_candidate")),
                ("h l", t("help_level")),
                ("Enter", t("help_select_and_show")),
                ("Esc", t("help_back_or_cancel")),
                ("F1", t("help_help")),
            ],
        )],
    );
}

pub(crate) use context::{State, input, observe, observe_recording};
pub(crate) use window::{lift, pane, restore, show, summon, viewport};
mod context;
mod overlays;
mod pages;
mod placement;
mod song;
mod window;

pub(super) fn body(app: &mut App, ui: &mut egui::Ui) {
    use context::Target;
    match app.help.target {
        Target::Mml => overlays::mml(ui),
        Target::Palette => overlays::palette(ui),
        Target::Recording => overlays::recording(ui),
        Target::Mixer => overlays::mixer(ui),
        Target::Singer => overlays::singer(ui),
        Target::Recent => overlays::recent(ui),
        Target::LayoutHistory => {
            overlays::layout_history(ui, app.layout_picker.title().unwrap_or(t("layout_history")))
        }
        Target::Selection => overlays::selection(ui),
        Target::SelectionMenu => {
            ui.heading(t("help_range_menu"));
            egui::Grid::new("selection-menu-help").show(ui, |ui| {
                key_groups(
                    ui,
                    &[(
                        Color32::from_rgb(0xe6, 0xdb, 0x74),
                        &[("Esc", t("help_back"))],
                    )],
                );
            });
        }
        Target::Layers => {
            if crate::view::layers::keyboard::help(ui) {
                app.help_open = false;
            }
        }
        Target::Effects => {
            if crate::view::effects::keyboard::help(ui) {
                app.help_open = false;
            }
        }
        Target::Drums => {
            let melody = crate::view::drums::melody::active(app);
            if let Some(l) = &app.loaded {
                let name = if melody {
                    "Step sequencer"
                } else {
                    "Drum sequencer"
                };
                ui.heading(format!("{name} · {}", l.track_titles[app.track]));
            }
            if melody {
                pages::melody(ui);
            } else if crate::view::drums::kit::active(app) {
                pages::kit(ui);
            } else {
                pages::drums(ui);
            }
        }
        Target::Macro => pages::macros(ui),
        Target::Picker => {
            if let Some(title) = app.parameter_editor.help_title() {
                ui.heading(format!("{title} / Automation"));
            }
            pages::picker(ui);
        }
        Target::Scene => pages::arrangement(ui, crate::view::patterns::workspace::Pane::Scene),
        Target::Song => pages::arrangement(ui, crate::view::patterns::workspace::Pane::Song),
        Target::Views => {
            ui.heading(t("help_views"));
            egui::Grid::new("view-palette-help").show(ui, view_rows);
        }
        target => {
            ui.heading(match target {
                Target::Piano => t("help_piano_roll"),
                Target::Tempo => "Tempo curve",
                Target::Parameter => "Parameter curve",
                Target::Overview => "Track Overview",
                _ => "Event list",
            });
            egui::Grid::new("help-keys").show(ui, |ui| match target {
                Target::Piano => piano_roll::rows(ui),
                Target::Tempo => tempo_curve::rows(ui),
                Target::Parameter => parameter_curve::rows(ui),
                Target::Overview => {
                    track_overview::rows(ui, crate::view::track_overview::is_song(app))
                }
                _ => event_list(ui),
            });
            close_guide(ui);
        }
    }
}

#[cfg(test)]
mod tests;

mod piano_roll;
mod tempo_curve;
mod track_overview;

mod parameter_curve;

#[cfg(test)]
mod context_tests;

#[cfg(test)]
pub(crate) fn test_target(a: &App) -> String {
    format!("{:?}", a.help.target)
}
#[cfg(test)]
mod native_tests;

#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod overlay_tests;
#[cfg(test)]
mod pane_tests;
