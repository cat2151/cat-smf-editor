use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};

pub(super) fn rows(ui: &mut egui::Ui) {
    super::key_groups(
        ui,
        &[
            (
                Color32::from_rgb(0xe6, 0xdb, 0x74),
                &[
                    ("Ctrl+,", t("help_settings_menu")),
                    ("Ctrl+Z", t("help_undo")),
                    ("V", "Notes / Raw"),
                    ("i", t("help_mml_chords")),
                    ("c", "Chord timing"),
                    (t("help_note_edges_drag"), t("help_start_position_length")),
                ],
            ),
            (
                Color32::from_rgb(0xa6, 0xe2, 0x2e),
                &[
                    (t("help_notes_left_click"), t("help_audition_or_position")),
                    ("p / Space", t("help_play_menu_or_replay")),
                    ("Shift+Space", t("help_stop_playback")),
                    ("F", t("help_follow_position")),
                ],
            ),
            (
                Color32::from_rgb(0xae, 0x81, 0xff),
                &[
                    (t("help_ab_left_drag"), t("help_set_range")),
                    (t("help_ab_right_click_drag"), t("help_move_edge")),
                    (t("help_ab_left_click"), t("help_clear")),
                ],
            ),
            (
                Color32::from_rgb(0x66, 0xd9, 0xef),
                &[
                    (t("help_blank_left_drag"), t("help_zoom_into_time_range")),
                    (t("help_notes_right_click_drag"), t("help_time_range_edge")),
                    (
                        t("help_minimap_left_click_drag"),
                        t("help_position_or_viewport"),
                    ),
                    (t("help_top_zoom_click"), t("help_zoom_time_in_out")),
                    (t("help_left_zoom_click"), t("help_zoom_pitch_in_out")),
                    (t("help_zoom_bar_left_drag"), t("help_zoom_into_range")),
                    (t("help_wheel"), t("help_scroll_time")),
                    ("Ctrl+→ ←", t("help_next_previous_track")),
                    ("F2", t("help_rename_track")),
                ],
            ),
            (
                Color32::from_gray(190),
                &[("Ctrl+, → r", t("help_maximize"))],
            ),
        ],
    );
}
