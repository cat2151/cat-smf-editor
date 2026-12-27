use crate::view::patterns::workspace::Pane;
use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};

pub(super) fn drums(ui: &mut egui::Ui) {
    egui::Grid::new("drum-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::LIGHT_BLUE,
                &[
                    ("h j k l", t("help_move")),
                    ("Ctrl+→ ←", t("help_next_previous_track")),
                    ("V", "Notes / Raw"),
                    ("f", "Step"),
                    ("Enter", t("help_drum_enter")),
                    ("X", "Effects"),
                    ("PageUp / PageDown", t("help_measure")),
                    ("[ / ]", t("help_a_measure")),
                    ("Shift+[ / ]", t("help_b_measure")),
                    ("R", "Loop"),
                    ("S", "Loop Solo"),
                    ("M", "Mute"),
                    ("Space", t("help_replay")),
                    ("Shift+Space", t("help_stop")),
                    ("Shift+R", "Virtual MIDI keyboard"),
                    ("Ctrl+Z", t("help_undo")),
                    ("Esc", t("help_close")),
                ],
            )],
        );
    });
}

pub(super) fn picker(ui: &mut egui::Ui) {
    egui::Grid::new("parameter-picker-help").show(ui, |ui| {
        crate::view::help::key_groups(
            ui,
            &[(
                egui::Color32::LIGHT_BLUE,
                &[
                    ("↑ ↓", t("help_select_parameter_preview")),
                    ("PageUp / PageDown", t("help_move_ten_candidates")),
                    ("Ctrl+Home / Ctrl+End", t("help_first_last_candidate")),
                    ("Shift+Space", t("help_stop_playback")),
                    ("Esc", t("help_close")),
                ],
            )],
        );
    });
}

pub(super) fn arrangement(ui: &mut egui::Ui, p: Pane) {
    if p == Pane::Song {
        super::song::rows(ui);
        return;
    }
    ui.heading(p.title());
    let mut editing = vec![
        ("Enter", "Put"),
        ("E", t("help_edit_body")),
        ("Shift+E", t("help_edit_part")),
        ("N", t("help_new_pattern")),
        ("Shift+R", "Virtual MIDI keyboard"),
        ("Delete", t("help_remove_placement")),
    ];
    if p == Pane::Song {
        editing.push(("Shift+Delete", t("help_delete_candidate_pattern")));
    }
    editing.extend([("Ctrl+Z", "Undo"), ("Ctrl+/", t("help_comment_out"))]);
    egui::Grid::new((p.title(), "help")).show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (Color32::from_rgb(0xe6, 0xdb, 0x74), &editing),
                (
                    Color32::from_rgb(0x66, 0xd9, 0xef),
                    &[
                        ("← → / ↑ ↓", t("help_measure_or_lane")),
                        ("PageUp / PageDown", t("help_select_part")),
                        ("Ctrl+← → ↑ ↓", t("help_move_placement")),
                    ],
                ),
                (
                    Color32::from_rgb(0xa6, 0xe2, 0x2e),
                    &[
                        ("Space", t("help_play")),
                        ("Shift+Space", t("help_stop")),
                        ("P", t("help_play_menu")),
                    ],
                ),
            ],
        );
        ui.end_row();
        let windows: &[(&str, &str)] = if p == Pane::Song {
            &[("S", "Scene window"), ("Esc", "Event list")]
        } else {
            &[("Esc", "Event list")]
        };
        super::key_groups(ui, &[(Color32::from_rgb(0xae, 0x81, 0xff), windows)]);
    });
}

pub(super) fn macros(ui: &mut egui::Ui) {
    ui.heading(t("help_macro_title"));
    egui::Grid::new("macro-help").show(ui, |ui| {
        crate::view::help::key_groups(
            ui,
            &[(
                egui::Color32::from_rgb(0x66, 0xd9, 0xef),
                &[
                    ("j k", t("help_select_macro")),
                    ("h l", t("help_value")),
                    ("1–9… + h j k l", t("help_repeat_count")),
                    ("[ / ]", t("help_step_size")),
                    ("Home / End", t("help_minimum_maximum")),
                    ("PageUp / PageDown", t("help_switch_variation")),
                    ("r", t("help_randomize_variation_range")),
                    ("Shift+R", t("help_randomize_full_range")),
                ],
            )],
        );
    });
    crate::view::help::close_guide(ui);
}

pub(super) fn melody(ui: &mut egui::Ui) {
    egui::Grid::new("melody-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::LIGHT_BLUE,
                &[
                    ("h j k l", t("help_pitch_or_step")),
                    ("Shift+J / K", "1 octave"),
                    ("/", t("help_filter_rows")),
                    ("f", "Note"),
                    ("Shift+L / H", t("help_lengthen_shorten")),
                    ("Shift+T", t("help_instrument_layers")),
                    ("X", "Effects"),
                    (t("help_blank_left_drag"), t("help_enter_note")),
                    (t("help_note_right_edge_left_drag"), t("help_length")),
                    ("Wheel / Scrollbar", t("help_scroll")),
                    ("PageUp / PageDown", t("help_measure")),
                    ("[ / ]", t("help_a_measure")),
                    ("Shift+[ / ]", t("help_b_measure")),
                    ("R", "Loop"),
                    ("S", "Loop Solo"),
                    ("Space", t("help_replay")),
                    ("Shift+Space", t("help_stop")),
                    ("Ctrl+Z", t("help_undo")),
                    ("Esc", t("help_cancel_or_close")),
                ],
            )],
        )
    });
}

pub(super) fn kit(ui: &mut egui::Ui) {
    egui::Grid::new("kit-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::LIGHT_BLUE,
                &[
                    ("h j k l", t("help_note_or_item")),
                    ("Enter", t("help_kit_enter")),
                    ("f", "Step"),
                    ("Shift+F10", "Step menu"),
                    ("/", t("help_search_rows")),
                    ("N", t("help_assign_note")),
                    ("A", t("help_add_four_rows")),
                    ("PageUp / PageDown", t("help_measure")),
                    ("[ / ]", t("help_a_measure")),
                    ("Shift+[ / ]", t("help_b_measure")),
                    ("M", "Mute"),
                    ("Wheel", t("help_kit_wheel")),
                    ("R", "Loop"),
                    ("S", "Loop Solo"),
                    ("X", "Effects"),
                    ("Space", t("help_replay")),
                    ("Shift+Space", t("help_stop")),
                    ("Shift+R", "Virtual MIDI keyboard"),
                    ("Ctrl+Z", t("help_undo")),
                    ("Esc", t("help_close")),
                ],
            )],
        )
    });
}
