//! The Drum kit grid, its note picker and the melody grid drawn in English have no Japanese.
use super::tests::key;
use super::*;
use crate::view::tests::language::{assert_english, drawn};

fn kit() -> App {
    let mut a = super::super::kit_edit_tests::fixture(8);
    super::super::open(&mut a);
    sync(&mut a);
    a
}

#[test]
fn the_kit_its_picker_and_the_melody_grid_are_english() {
    let texts = drawn(&mut kit(), &egui::Context::default());
    assert_english("kit", &texts, &["kit_add_four_rows"]);

    let mut a = kit();
    let c = egui::Context::default();
    key(&mut a, &c, Key::N, egui::Modifiers::NONE);
    assert!(a.drum_editor.kit.picker.is_some(), "{:?}", a.load_error);
    let texts = drawn(&mut a, &c);
    assert_english("kit picker", &texts, &["kit_note_search", "kit_audition"]);

    let mut a = super::super::melody_tests::fixture();
    let texts = drawn(&mut a, &egui::Context::default());
    assert_english("melody", &texts, &["melody_edit_layers"]);
}
