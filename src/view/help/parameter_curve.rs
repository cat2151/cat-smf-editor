use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};
pub(super) fn rows(ui: &mut egui::Ui) {
    super::key_groups(
        ui,
        &[(
            Color32::from_rgb(0xe6, 0xdb, 0x74),
            &[
                ("h l", t("help_select_point")),
                ("j k", t("help_select_control")),
                ("a / Delete", t("help_add_delete_point")),
                ("Enter", t("help_edit_point_control")),
                ("↑ ↓", t("help_edited_value_or_variation")),
                (t("help_circle_square_drag"), "Point / Control"),
                (t("help_circle_right_click"), t("help_delete_point")),
                ("Ctrl+Z", t("help_undo")),
                ("V", "Notes / Raw"),
                ("PageUp / PageDown", t("help_zoom_time")),
                (t("help_minimap_drag"), t("help_visible_range")),
                (t("help_ab_left_drag"), t("help_set_range")),
                (t("help_ab_right_drag"), t("help_move_edge")),
                (t("help_notes_left_click"), t("help_playback_position")),
                ("p / Space", t("help_play_menu_or_replay")),
                ("Shift+Space", t("help_stop_playback")),
                ("F", t("help_follow_position_short")),
                ("Ctrl+→ ←", t("help_next_previous_track_lower")),
                ("F2", t("help_rename_track")),
                ("Esc", t("help_close")),
            ],
        )],
    );
}
