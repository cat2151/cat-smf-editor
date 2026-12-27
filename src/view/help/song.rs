use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};

pub(super) fn rows(ui: &mut egui::Ui) {
    ui.heading("Pattern / Song");
    ui.heading(t("help_candidates"));
    egui::Grid::new("song-candidate-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::from_rgb(0x66, 0xd9, 0xef),
                &[
                    ("j k", t("help_select_candidate")),
                    ("f", t("help_placement_target")),
                    ("E", t("help_edit_selected_candidate")),
                    ("Shift+Delete", t("help_delete_candidate_pattern")),
                    ("Esc", "Event list"),
                ],
            )],
        );
    });
    ui.heading(t("help_cells"));
    egui::Grid::new("song-cell-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::from_rgb(0xe6, 0xdb, 0x74),
                &[
                    ("h j k l", t("help_measure_and_lane")),
                    ("f", t("help_place")),
                    ("Esc", t("help_candidates")),
                    ("E", t("help_edit_cell")),
                    ("Ctrl+← → ↑ ↓", t("help_move_placement")),
                    ("Delete", t("help_remove_placement")),
                    ("Ctrl+/", t("help_comment_out")),
                ],
            )],
        );
    });
    ui.heading("Timeline");
    egui::Grid::new("song-timeline-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[(
                Color32::from_rgb(0xae, 0x81, 0xff),
                &[
                    (t("help_zoom_click"), t("help_zoom_time_in_out")),
                    (t("help_zoom_left_drag"), t("help_zoom_into_range")),
                    (t("help_zoom_wheel"), t("help_zoom_time_in_out")),
                    (t("help_ab_left_drag"), t("help_set_range")),
                    (t("help_ab_right_click_drag"), t("help_move_edge")),
                    (t("help_ab_left_click"), t("help_clear")),
                ],
            )],
        );
    });
    ui.heading(t("help_common"));
    egui::Grid::new("song-common-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (
                    Color32::from_rgb(0xf9, 0x26, 0x72),
                    &[
                        ("N", t("help_new_pattern")),
                        ("Ctrl+Z", "Undo"),
                        ("Shift+R", "Virtual MIDI keyboard"),
                    ],
                ),
                (
                    Color32::from_rgb(0xa6, 0xe2, 0x2e),
                    &[
                        ("Space", t("help_play")),
                        ("Shift+Space", t("help_stop")),
                        ("P", t("help_play_menu")),
                        ("S", "Scene window"),
                        ("PageUp / PageDown", t("help_zoom_time_in_out")),
                    ],
                ),
            ],
        );
    });
}
