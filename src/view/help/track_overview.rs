use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};

pub(super) fn rows(ui: &mut egui::Ui, song: bool) {
    super::key_groups(
        ui,
        &[
            (
                Color32::from_rgb(0xe6, 0xdb, 0x74),
                &[
                    ("Ctrl+,", t("help_settings_menu")),
                    ("Ctrl+Z", t("help_undo")),
                ],
            ),
            (
                Color32::from_rgb(0xa6, 0xe2, 0x2e),
                &[
                    (
                        "Enter",
                        if song {
                            t("help_play_song")
                        } else {
                            t("help_play_all_tracks")
                        },
                    ),
                    (t("help_right_click"), t("help_play_go_menu")),
                    (
                        "T",
                        if song {
                            t("help_play_container")
                        } else {
                            t("help_play_track")
                        },
                    ),
                    (
                        "G",
                        if song {
                            t("help_pattern_body")
                        } else {
                            t("help_go_to_track")
                        },
                    ),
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
                    ("← →", t("help_measure")),
                    (
                        "↑ ↓",
                        if song {
                            t("help_container_or_row")
                        } else {
                            "track"
                        },
                    ),
                    (
                        t("help_minimap_left_click_drag"),
                        t("help_position_or_viewport"),
                    ),
                    (t("help_top_zoom_click"), t("help_zoom_time_in_out")),
                    (t("help_left_zoom_click"), t("help_zoom_track_height")),
                    (t("help_zoom_bar_left_drag"), t("help_zoom_into_range")),
                    (t("help_wheel"), t("help_scroll_time")),
                ],
            ),
        ],
    );
}
