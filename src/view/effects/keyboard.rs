use cat_smf_editor::i18n::t;
use eframe::egui;

pub(crate) fn help(ui: &mut egui::Ui) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.heading(t("help_effects_title"));
        if crate::view::help::windowed(ui) && ui.button("×").clicked() {
            close = true;
        }
    });
    egui::Grid::new("effect-help").show(ui, |ui| {
        crate::view::help::key_groups(
            ui,
            &[
                (
                    egui::Color32::from_rgb(0x66, 0xd9, 0xef),
                    &[("j k", t("help_effects")), ("Shift+j k", t("help_order"))],
                ),
                (
                    egui::Color32::from_rgb(0xf9, 0x26, 0x72),
                    &[
                        ("a / x", t("help_add_or_replace")),
                        ("b", "bypass"),
                        ("Delete", t("help_delete")),
                        ("Enter / Esc", t("help_close")),
                        ("Ctrl+Z", t("help_undo")),
                    ],
                ),
            ],
        );
    });
    crate::view::help::close_guide(ui);
    close
}
