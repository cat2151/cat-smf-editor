use super::*;
use crate::view::dock::ViewKind;

fn names(presets: &[Preset]) -> Vec<&str> {
    presets.iter().map(|preset| preset.name.as_str()).collect()
}

#[test]
fn every_preset_of_the_file_parses_and_validates() {
    let presets = parse(BUNDLED).unwrap();
    assert_eq!(
        names(&presets),
        [
            "一覧と五線譜",
            "ノート編集",
            "曲を組む",
            "ミックス",
            "作者の配置"
        ]
    );
    for preset in &presets {
        let spec = preset
            .spec
            .as_ref()
            .unwrap_or_else(|e| panic!("{}: {e}", preset.name));
        let layout = spec.resolve(true, false);
        layout.validate().unwrap();
        assert!(spec.root.is_some(), "{} sets the main window", preset.name);
        assert!(
            layout.views().contains(&ViewKind::EventList),
            "{}",
            preset.name
        );
    }
}

#[test]
fn the_checkout_file_is_the_one_listed() {
    let loaded = load().unwrap();
    assert_eq!(names(&loaded), names(&parse(BUNDLED).unwrap()));
}

#[test]
fn the_authors_preset_is_the_layout_toml_of_the_checkout() {
    let presets = parse(BUNDLED).unwrap();
    let author = presets.last().unwrap().spec.as_ref().unwrap();
    assert_eq!(
        author,
        &super::super::parse(super::super::TEMPLATE).unwrap()
    );
}

#[test]
fn a_nameless_preset_is_reported_and_the_rest_are_listed() {
    let text = "[[preset]]\nname = \"one\"\n[preset.root]\nview = \"event_list\"\n\
        [[preset]]\n[preset.root]\nview = \"score\"\n\
        [[preset]]\nname = \" \"\n\
        [[preset]]\nname = \"broken\"\n[preset.root]\nview = \"no_such_view\"\n\
        [[preset]]\nname = \"twice\"\n[preset.root]\n\
        row = [{ view = \"event_list\" }, { view = \"event_list\" }]\n\
        [[preset]]\nname = \"last\"\n[preset.root]\nview = \"event_list\"\n";
    let presets = parse(text).unwrap();
    assert_eq!(
        names(&presets),
        ["one", "#2", "#3", "broken", "twice", "last"]
    );
    let ok: Vec<bool> = presets.iter().map(|preset| preset.spec.is_ok()).collect();
    assert_eq!(ok, [true, false, false, false, false, true]);
    assert!(presets[1].spec.as_ref().unwrap_err().contains("name"));
    assert!(
        presets[4]
            .spec
            .as_ref()
            .unwrap_err()
            .contains("placed twice")
    );
}

#[test]
fn only_presets_are_allowed_at_the_top() {
    for text in [
        "[root]\nview = \"event_list\"\n",
        "preset = 1\n",
        "[preset]\nname = \"one\"\n",
        "[[preset]]\nname = \"one\"\n[[window]]\nview = \"mixer\"\n",
    ] {
        let error = parse(text).err().unwrap_or_else(|| panic!("{text}"));
        assert!(error.starts_with(FILE), "{error}");
    }
    assert!(parse("").unwrap().is_empty());
}
