use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32, RichText};

fn group(ui: &mut egui::Ui, color: Color32, rows: &[(&str, &str)]) {
    for (key, action) in rows {
        ui.label(RichText::new(*key).monospace().color(color));
        ui.label(*action);
        ui.end_row();
    }
    ui.end_row();
}

pub(super) fn rows(ui: &mut egui::Ui) {
    group(
        ui,
        Color32::from_rgb(0xe6, 0xdb, 0x74),
        &[
            ("Ctrl+,", t("help_settings_menu")),
            ("Ctrl+Z", t("help_undo")),
            ("V", "Notes / Raw"),
            ("i", t("help_mml_chords")),
            (t("help_blank_left_click_drag"), t("help_add_move_tempo")),
            (t("help_circle_square_drag"), t("help_tempo_or_curve")),
            (t("help_circle_right_click"), t("help_delete_tempo")),
            (t("help_dashed_line_drag"), t("help_reference_bpm")),
        ],
    );
    group(
        ui,
        Color32::from_rgb(0xf9, 0x26, 0x72),
        &[(t("help_trill_text_click"), t("help_length_and_interval"))],
    );
    group(
        ui,
        Color32::from_rgb(0xa6, 0xe2, 0x2e),
        &[
            (t("help_notes_left_click"), t("help_audition_or_position")),
            ("p / Space", t("help_play_menu_or_replay")),
            ("Shift+Space", t("help_stop_playback")),
            ("F", t("help_follow_position")),
        ],
    );
    group(
        ui,
        Color32::from_rgb(0xae, 0x81, 0xff),
        &[
            (t("help_ab_left_drag"), t("help_set_range")),
            (t("help_ab_right_click_drag"), t("help_move_edge")),
            (t("help_ab_left_click"), t("help_clear")),
        ],
    );
    group(
        ui,
        Color32::from_rgb(0x66, 0xd9, 0xef),
        &[
            (t("help_notes_left_drag"), t("help_zoom_into_time_range")),
            (t("help_notes_right_click_drag"), t("help_time_range_edge")),
            (
                t("help_minimap_left_click_drag"),
                t("help_position_or_viewport"),
            ),
            (t("help_top_zoom_click"), t("help_zoom_time_in_out")),
            (t("help_left_zoom_click"), t("help_zoom_bpm_in_out")),
            (t("help_zoom_bar_left_drag"), t("help_zoom_into_range")),
            (t("help_wheel"), t("help_scroll_time")),
            ("Ctrl+→ ←", t("help_next_previous_track")),
            ("F2", t("help_rename_track")),
        ],
    );
    group(
        ui,
        Color32::from_gray(190),
        &[("Ctrl+, → m", t("help_maximize"))],
    );
}
