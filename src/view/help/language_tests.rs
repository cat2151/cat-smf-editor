//! Every help page drawn in English has no Japanese left.
use super::context::Target;
use cat_smf_editor::i18n::contains_japanese;
use eframe::egui;

const TARGETS: [Target; 22] = [
    Target::Main,
    Target::Piano,
    Target::Tempo,
    Target::Parameter,
    Target::Overview,
    Target::Layers,
    Target::Effects,
    Target::Drums,
    Target::Macro,
    Target::Picker,
    Target::Scene,
    Target::Song,
    Target::Views,
    Target::Mml,
    Target::Palette,
    Target::Recording,
    Target::Mixer,
    Target::Singer,
    Target::Recent,
    Target::Selection,
    Target::SelectionMenu,
    Target::LayoutHistory,
];

/// Fails to compile when a target is added without being listed in `TARGETS`.
fn listed(target: Target) {
    match target {
        Target::Main
        | Target::Piano
        | Target::Tempo
        | Target::Parameter
        | Target::Overview
        | Target::Layers
        | Target::Effects
        | Target::Drums
        | Target::Macro
        | Target::Picker
        | Target::Scene
        | Target::Song
        | Target::Views
        | Target::Mml
        | Target::Palette
        | Target::Recording
        | Target::Mixer
        | Target::Singer
        | Target::Recent
        | Target::Selection
        | Target::SelectionMenu
        | Target::LayoutHistory => {}
    }
}

fn draw(mut page: impl FnMut(&mut egui::Ui)) -> Vec<String> {
    let c = egui::Context::default();
    let output = crate::egui_frame::headless(c.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1600.0, 3000.0),
            )),
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, &mut page);
        },
    ));
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn assert_english(page: &str, texts: &[String]) {
    assert!(!texts.is_empty(), "{page}: nothing drawn");
    let japanese: Vec<_> = texts.iter().filter(|t| contains_japanese(t)).collect();
    assert!(japanese.is_empty(), "{page}: {japanese:?}");
}

#[test]
fn every_help_page_is_drawn_without_japanese() {
    let mut a = crate::view::tests::app(cat_smf_editor::edit::tracks::new_song());
    for target in TARGETS {
        listed(target);
        a.help.target = target;
        let texts = draw(|ui| super::body(&mut a, ui));
        assert_english(&format!("{target:?}"), &texts);
    }
    // Pages that `body` picks by the editor's state rather than by the target.
    let grid = |rows: fn(&mut egui::Ui)| {
        draw(move |ui| {
            egui::Grid::new("page").show(ui, rows);
        })
    };
    assert_english("drums", &draw(super::pages::drums));
    assert_english("kit", &draw(super::pages::kit));
    assert_english("melody", &draw(super::pages::melody));
    assert_english(
        "song overview",
        &grid(|ui| super::track_overview::rows(ui, true)),
    );
    assert_english(
        "track overview",
        &grid(|ui| super::track_overview::rows(ui, false)),
    );
}

#[test]
fn the_help_window_and_its_close_key_are_english() {
    let mut a = crate::view::tests::app(cat_smf_editor::edit::tracks::new_song());
    a.help_open = true;
    let c = super::native_tests::context();
    let _ = crate::egui_frame::headless(c.run_pass(Default::default(), |c| super::show(&mut a, c)));
    let texts = super::native_tests::texts(&c);
    assert!(
        texts
            .iter()
            .any(|t| t == cat_smf_editor::i18n::t("help_escape_closes"))
    );
    assert_english("window", &texts);
    let b: egui::ViewportBuilder = c
        .data(|d| d.get_temp(egui::Id::unique("help-builder")))
        .unwrap();
    assert_english("window title", &[b.title.unwrap()]);
}
