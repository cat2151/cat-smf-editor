//! The list offers the built-in layout and the history, and names and pins a history file
//! without changing the selected row or the layout shown.
use super::*;
use crate::store::layout::HISTORY;
use crate::view::patterns::workspace_tests::text;

fn older() -> Spec {
    parse(SECOND).unwrap()
}

fn newer() -> Spec {
    Spec {
        root: Some(dragged()),
        docks: vec![],
    }
}

/// The list over a history holding `older` and then `newer`.
fn listed() -> Fixture {
    let mut f = fixture();
    let directory = f.directory.path().join(HISTORY);
    history::save(&directory, &older()).unwrap();
    history::save(&directory, &newer()).unwrap();
    open_history(&mut f.a);
    redraw(&mut f.a, &f.c);
    f
}

fn session(f: &Fixture) -> &Session {
    f.a.layout_picker.0.as_ref().unwrap()
}

fn labels(f: &Fixture) -> Vec<String> {
    session(f)
        .rows
        .iter()
        .map(|row| row.label.clone())
        .collect()
}

fn entries(f: &Fixture) -> Vec<history::Entry> {
    history::entries(&f.directory.path().join(HISTORY)).unwrap()
}

fn stamps(f: &Fixture) -> Vec<String> {
    entries(f).into_iter().map(|entry| entry.stamp).collect()
}

fn type_name(f: &mut Fixture, name: &str) {
    text(&mut f.a, &f.c, viewport(), name);
    redraw(&mut f.a, &f.c);
}

#[test]
fn the_rows_are_original_default_then_history() {
    let mut f = listed();
    let stamps = stamps(&f);
    assert_eq!(stamps.len(), 2);
    assert_eq!(
        labels(&f),
        [
            t("layout_history_default").to_owned(),
            stamps[0].clone(),
            stamps[1].clone()
        ]
    );
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &Spec::default()));
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &newer()), "newest first");
    press(&mut f, Key::ArrowDown);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &older()));
    press(&mut f, Key::Escape);
    assert_eq!(f.a.layout.spec, parse(FILE).unwrap());
}

#[test]
fn f2_names_the_selected_layout_and_the_name_shows_in_the_list() {
    let mut f = listed();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::F2);
    assert!(session(&f).naming.is_some());
    type_name(&mut f, "Mine");
    press(&mut f, Key::Enter);
    assert!(f.a.layout_picker.active(), "naming keeps the list open");
    assert!(session(&f).naming.is_none());
    assert_eq!(entries(&f)[0].name(), Some("Mine"));
    assert_eq!(labels(&f)[1], "Mine");
    assert_eq!(session(&f).selected, 2);
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &newer()));
    press(&mut f, Key::F2);
    assert_eq!(session(&f).naming.as_ref().unwrap().draft, "Mine");
}

#[test]
fn p_pins_and_the_row_moves_to_the_front() {
    let mut f = listed();
    let older_stamp = stamps(&f)[1].clone();
    for _ in 0..3 {
        press(&mut f, Key::ArrowDown);
    }
    press(&mut f, Key::P);
    assert!(entries(&f)[0].pinned());
    assert_eq!(labels(&f)[1], older_stamp, "the pinned row comes first");
    assert_eq!(session(&f).selected, 2, "the list stays on the pinned row");
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &older()));
    press(&mut f, Key::P);
    assert!(entries(&f).iter().all(|entry| !entry.pinned()));
    assert_eq!(labels(&f)[2], older_stamp);
    assert_eq!(session(&f).selected, 3);
}

#[test]
fn escape_in_the_name_field_keeps_the_picker_open() {
    let mut f = listed();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::F2);
    type_name(&mut f, "Mine");
    press(&mut f, Key::Escape);
    assert!(f.a.layout_picker.active());
    assert!(session(&f).naming.is_none());
    assert!(entries(&f).iter().all(|entry| entry.name().is_none()));
    assert_eq!(focus::root(&f.a), layout_of(&f.a, &newer()));
    press(&mut f, Key::Escape);
    assert!(!f.a.layout_picker.active());
}

#[test]
fn naming_the_layout_before_preview_puts_it_aside_with_the_name() {
    let mut f = listed();
    press(&mut f, Key::F2);
    type_name(&mut f, "Here");
    press(&mut f, Key::Enter);
    let named: Vec<_> = entries(&f)
        .into_iter()
        .filter(|entry| entry.name() == Some("Here"))
        .map(|entry| entry.snapshot.unwrap().spec)
        .collect();
    assert_eq!(named, vec![parse(FILE).unwrap()]);
    assert_eq!(session(&f).selected, ORIGINAL_ROW);
    assert!(
        session(&f)
            .original_entry()
            .and_then(history::Entry::name)
            .is_some_and(|name| name == "Here"),
        "the first row shows the name"
    );
}

#[test]
fn enter_while_composing_stays_in_the_name_field() {
    let mut f = listed();
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::ArrowDown);
    press(&mut f, Key::F2);
    let ime = |text: &str| {
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    frame(&mut f.a, &f.c, viewport(), vec![ime("なまえ")]);
    frame(
        &mut f.a,
        &f.c,
        viewport(),
        vec![
            egui::Event::Ime(egui::ImeEvent::Commit("名前".into())),
            egui::Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    redraw(&mut f.a, &f.c);
    assert!(session(&f).naming.is_some(), "Enter went to the IME");
    assert!(entries(&f).iter().all(|entry| entry.name().is_none()));
}

#[test]
fn a_history_without_a_directory_lists_only_the_default_layout() {
    let (mut a, c, ..) = verification_song();
    redraw(&mut a, &c);
    open_history(&mut a);
    let session = a.layout_picker.0.as_ref().unwrap();
    assert_eq!(session.rows.len(), 1);
    assert!(!session.can_name());
}
