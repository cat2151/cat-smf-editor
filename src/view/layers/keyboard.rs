use cat_smf_editor::i18n::t;
use eframe::egui;

pub(crate) fn help(ui: &mut egui::Ui) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.heading(t("help_layers_title"));
        if crate::view::help::windowed(ui) && ui.button("×").clicked() {
            close = true;
        }
    });
    egui::Grid::new("layer-help").show(ui, |ui| {
        crate::view::help::key_groups(
            ui,
            &[
                (
                    egui::Color32::from_rgb(0x66, 0xd9, 0xef),
                    &[("j k / h l", t("help_layer_or_item"))],
                ),
                (
                    egui::Color32::from_rgb(0xf9, 0x26, 0x72),
                    &[
                        ("Enter", t("help_select_instrument_or_number")),
                        ("o / i", "Octave +1 / −1"),
                        ("] / [", t("help_layer_volume")),
                        ("m / s", "mute / solo"),
                        ("a / Delete", t("help_duplicate_delete")),
                        ("f", "Spectrum / Lissajous"),
                        ("u", "Automation"),
                        ("Ctrl+Z", t("help_undo")),
                    ],
                ),
            ],
        );
    });
    crate::view::help::close_guide(ui);
    close
}
