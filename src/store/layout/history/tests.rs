use super::*;
use crate::view::dock::{Node, ViewKind};

fn spec(view: ViewKind) -> Spec {
    Spec {
        root: Some(Node::Row(vec![
            (Node::View(ViewKind::EventList), 2.0),
            (Node::View(view), 0.37),
        ])),
        docks: Vec::new(),
    }
}

fn stamps(directory: &Path) -> Vec<String> {
    entries(directory)
        .unwrap()
        .into_iter()
        .map(|entry| entry.stamp)
        .collect()
}

#[test]
fn the_same_layout_is_kept_once() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let first = "2026-12-22_10-00-00";
    save_at(directory, first, &spec(ViewKind::Score)).unwrap();
    save_at(directory, first, &spec(ViewKind::PianoRoll)).unwrap();
    save_at(directory, "2026-12-22_10-00-01", &spec(ViewKind::Score)).unwrap();
    assert_eq!(
        stamps(directory),
        [format!("{first}_002"), format!("{first}_001")]
    );
    let saved = entries(directory).unwrap();
    assert_eq!(
        saved[1].snapshot.as_ref().unwrap().spec,
        spec(ViewKind::Score)
    );
    assert!(!directory.join("2026-12-22_10-00-01_001.toml").exists());
}

#[test]
fn a_name_and_a_pin_are_written_into_the_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    save(directory, &spec(ViewKind::Score)).unwrap();
    let entry = entries(directory).unwrap().remove(0);
    assert_eq!(entry.stamp.len(), "2026-12-22_10-00-00_001".len());
    assert_eq!((entry.name(), entry.pinned()), (None, false));

    rename(directory, &entry, "普段の \"作業\"").unwrap();
    set_pinned(directory, &entry, true).unwrap();
    let text = fs::read_to_string(&entry.path).unwrap();
    let top: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(top["pinned"], toml::Value::Boolean(true), "{text}");
    assert_eq!(top["name"].as_str(), Some("普段の \"作業\""), "{text}");
    assert!(text.ends_with(&write(&spec(ViewKind::Score))), "{text}");
    let entry = entries(directory).unwrap().remove(0);
    assert_eq!(
        entry.snapshot.as_ref().unwrap(),
        &Snapshot {
            name: Some("普段の \"作業\"".into()),
            pinned: true,
            spec: spec(ViewKind::Score),
        }
    );
    // A name and a pin do not make another copy of the same layout.
    save(directory, &spec(ViewKind::Score)).unwrap();
    assert_eq!(entries(directory).unwrap().len(), 1);

    rename(directory, &entry, "").unwrap();
    set_pinned(directory, &entry, false).unwrap();
    let entry = entries(directory).unwrap().remove(0);
    assert_eq!((entry.name(), entry.pinned()), (None, false));
}

#[test]
fn pinned_come_first_then_newest() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let views = [
        ViewKind::Score,
        ViewKind::PianoRoll,
        ViewKind::Mixer,
        ViewKind::Song,
    ];
    for (second, view) in views.into_iter().enumerate() {
        save_at(
            directory,
            &format!("2026-12-22_10-00-0{second}"),
            &spec(view),
        )
        .unwrap();
    }
    for entry in entries(directory).unwrap() {
        if entry.stamp.contains("-00-00_") || entry.stamp.contains("-00-02_") {
            set_pinned(directory, &entry, true).unwrap();
        }
    }
    assert_eq!(
        stamps(directory),
        [
            "2026-12-22_10-00-02_001",
            "2026-12-22_10-00-00_001",
            "2026-12-22_10-00-03_001",
            "2026-12-22_10-00-01_001",
        ]
    );
}

#[test]
fn a_broken_snapshot_is_listed_as_an_error() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    fs::write(
        directory.join("2026-12-22_10-00-00_001.toml"),
        "[root]\nview = \"lissajous\"\n",
    )
    .unwrap();
    fs::write(directory.join("notes.toml"), "not a layout").unwrap();
    save_at(directory, "2026-12-22_10-00-01", &spec(ViewKind::Score)).unwrap();
    let listed = entries(directory).unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed[0].snapshot.is_ok());
    let error = listed[1].snapshot.as_ref().unwrap_err();
    assert!(error.contains("unknown variant `lissajous`"), "{error}");
    assert!(error.contains("2026-12-22_10-00-00_001.toml"), "{error}");
    assert!(!listed[1].pinned());
}

#[test]
fn a_missing_directory_has_no_entries() {
    let directory = tempfile::tempdir().unwrap();
    assert!(
        entries(&directory.path().join("layouts"))
            .unwrap()
            .is_empty()
    );
}
