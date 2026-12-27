use cat_smf_editor::i18n::t;
use eframe::egui::{self, Color32};

const EDIT: Color32 = Color32::from_rgb(0xe6, 0xdb, 0x74);
const MOVE: Color32 = Color32::from_rgb(0x66, 0xd9, 0xef);
const PLAY: Color32 = Color32::from_rgb(0xa6, 0xe2, 0x2e);
const SOUND: Color32 = Color32::from_rgb(0xf9, 0x26, 0x72);

/// Pads show their keys and the settings window the shortcuts of its rows, so only the rest is
/// listed.
pub(super) fn recording(ui: &mut egui::Ui) {
    ui.heading("Virtual MIDI keyboard");
    egui::Grid::new("recording-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (
                    PLAY,
                    &[
                        ("Space", t("help_start_recording")),
                        ("Shift+Space", t("help_stop_recording")),
                        ("↑ ↓", t("help_range_octave")),
                        ("Ctrl+E", "Phrase loop"),
                        ("Ctrl+Enter", "to song"),
                    ],
                ),
                (
                    SOUND,
                    &[
                        ("← → / Ctrl+P", "Container"),
                        ("Ctrl+Shift+N", "New container"),
                        ("Ctrl+T", t("help_select_instrument")),
                        ("Ctrl+X", "Effects"),
                        ("Ctrl+V", "Velocity"),
                        ("Ctrl+W", "Modulation"),
                    ],
                ),
                (
                    EDIT,
                    &[
                        ("Ctrl+,", t("help_settings")),
                        ("Ctrl+.", "Piano"),
                        ("Ctrl+J", "Capture"),
                        ("Esc", t("help_commit_pattern")),
                        ("Shift+Esc", t("help_discard_recording")),
                    ],
                ),
            ],
        );
    });
    ui.heading(t("help_settings"));
    egui::Grid::new("recording-settings-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (MOVE, &[("↑ ↓", t("help_select_item"))]),
                (
                    EDIT,
                    &[
                        ("← →", t("help_change_value")),
                        ("Shift+← →", t("help_change_value_coarse")),
                        ("Esc", t("help_close")),
                    ],
                ),
            ],
        );
    });
    ui.heading("Capture");
    egui::Grid::new("recording-capture-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (MOVE, &[("↑ ↓", t("help_select_phrase"))]),
                (PLAY, &[("Space", t("help_audition"))]),
                (
                    EDIT,
                    &[
                        ("Enter", t("help_make_pattern")),
                        ("Ctrl+Shift+Delete", t("help_clear_history")),
                        ("Esc", t("help_close")),
                    ],
                ),
            ],
        );
    });
}

pub(super) fn mml(ui: &mut egui::Ui) {
    ui.heading("MML / Chord progression");
    egui::Grid::new("mml-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (
                    EDIT,
                    &[
                        ("Ctrl+A", t("help_select_all")),
                        ("Ctrl+X / Ctrl+C / Ctrl+V", t("help_cut_copy_paste")),
                        ("Ctrl+Z", t("help_undo_input")),
                        (
                            "Backspace / Delete",
                            t("help_delete_previous_next_character"),
                        ),
                    ],
                ),
                (
                    MOVE,
                    &[
                        ("← → / ↑ ↓", t("help_move_character_line_audition")),
                        ("Home / End", t("help_line_start_end")),
                        ("Shift+← → ↑ ↓", t("help_select_characters")),
                    ],
                ),
                (PLAY, &[("Shift+Space", t("help_stop_playback"))]),
            ],
        );
    });
}

fn candidates(ui: &mut egui::Ui) {
    super::key_groups(
        ui,
        &[(
            MOVE,
            &[
                ("↑ ↓", t("help_select_candidate")),
                ("PageUp / PageDown", t("help_move_ten_candidates")),
                ("Ctrl+Home / Ctrl+End", t("help_first_last_candidate")),
            ],
        )],
    );
}

pub(super) fn palette(ui: &mut egui::Ui) {
    ui.heading(t("help_command_palette"));
    egui::Grid::new("command-palette-help").show(ui, |ui| {
        candidates(ui);
        ui.end_row();
        super::key_groups(
            ui,
            &[(
                EDIT,
                &[
                    ("F1", t("help_command_description")),
                    ("Enter", t("help_run")),
                    ("Esc", t("help_cancel")),
                ],
            )],
        );
    });
}

pub(super) fn singer(ui: &mut egui::Ui) {
    ui.heading("VOICEVOX voice");
    egui::Grid::new("singer-help").show(ui, |ui| {
        candidates(ui);
        ui.end_row();
        super::key_groups(ui, &[(EDIT, &[("Enter", t("help_confirm"))])]);
    });
}

pub(super) fn mixer(ui: &mut egui::Ui) {
    ui.heading("Mixer");
    egui::Grid::new("mixer-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (MOVE, &[("h l", t("help_select_track_or_master"))]),
                (
                    SOUND,
                    &[
                        ("j k", t("help_track_volume")),
                        ("Enter", t("help_effects")),
                        ("f", "Spectrum / Lissajous"),
                    ],
                ),
                (PLAY, &[("Shift+Space", t("help_stop_playback"))]),
                (
                    EDIT,
                    &[
                        ("Ctrl+Z", t("help_undo")),
                        ("m", t("help_close")),
                        ("Esc", "Event list"),
                    ],
                ),
            ],
        );
    });
}

pub(super) fn recent(ui: &mut egui::Ui) {
    ui.heading(t("help_recent_files"));
    egui::Grid::new("recent-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (
                    MOVE,
                    &[
                        ("j k", t("help_select_file_audition")),
                        ("PageUp / PageDown", t("help_move_ten_files")),
                    ],
                ),
                (
                    EDIT,
                    &[("Enter", t("help_open")), ("Esc", t("help_cancel"))],
                ),
                (PLAY, &[("Shift+Space", t("help_stop_preview"))]),
            ],
        );
    });
}

/// F2 and P are left out: the list's buttons already show them.
pub(super) fn layout_history(ui: &mut egui::Ui, title: &str) {
    ui.heading(title);
    egui::Grid::new("layout-history-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (MOVE, &[("↑ ↓", t("help_select_layout_preview"))]),
                (
                    EDIT,
                    &[("Enter", t("help_confirm")), ("Esc", t("help_cancel"))],
                ),
            ],
        );
    });
}

pub(super) fn selection(ui: &mut egui::Ui) {
    ui.heading(t("help_range_selection"));
    egui::Grid::new("selection-help").show(ui, |ui| {
        super::key_groups(
            ui,
            &[
                (
                    MOVE,
                    &[
                        ("j k / PageDown PageUp", t("help_row_or_ten_rows")),
                        ("l h / J K", t("help_measure_or_beat")),
                        ("Home / End", t("help_track_start_end_capital")),
                    ],
                ),
                (
                    EDIT,
                    &[
                        ("s", t("help_range_menu")),
                        ("Esc", t("help_back_or_cancel")),
                    ],
                ),
                (PLAY, &[("Shift+Space", t("help_stop_playback"))]),
            ],
        );
    });
}
