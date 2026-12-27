use super::*;
use cat_smf_editor::i18n::contains_japanese;

#[test]
fn every_candidate_of_the_open_palette_is_english() {
    let mut a = app();
    let c = egui::Context::default();
    open(&mut a, &c);
    let shown = labels(&mut a);
    assert!(shown.len() > 50, "{}", shown.len());
    let japanese: Vec<_> = shown.iter().filter(|l| contains_japanese(l)).collect();
    assert_eq!(japanese, Vec::<&String>::new());
}

#[test]
fn every_row_of_every_screen_is_english() {
    let a = app();
    let mut japanese = Vec::new();
    use commands::descriptions::tests::{displayed, screens};
    for screen in screens() {
        for command in displayed(commands::definitions(&a, screen)) {
            for text in [command.label(), command.description().to_owned()] {
                if contains_japanese(&text) {
                    japanese.push(format!("{screen:?} {}: {text}", command.id));
                }
            }
        }
    }
    assert_eq!(japanese, Vec::<String>::new());
}

#[test]
fn help_is_found_by_its_english_and_japanese_names() {
    let mut a = app();
    let c = egui::Context::default();
    for text in ["help", "ヘルプ"] {
        open(&mut a, &c);
        query(&mut a, &c, text);
        assert!(listed(&mut a).contains(&"app.help".to_owned()), "{text}");
        press(&mut a, &c, Key::Escape);
    }
}
