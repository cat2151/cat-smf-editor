use super::*;
use crate::store::layout::{TEMPLATE, parse, tests::NESTED};
use crate::view::dock::Layout;

fn round_trip(spec: &Spec) {
    let text = write(spec);
    assert_eq!(&parse(&text).unwrap(), spec, "{text}");
}

#[test]
fn every_built_in_layout_reads_back_the_same() {
    round_trip(&Spec::default());
    for note_mode in [false, true] {
        for split in [false, true] {
            let layout = Layout::default_for(note_mode, split);
            round_trip(&Spec {
                root: Some(layout.root),
                docks: layout.docks,
            });
        }
    }
}

#[test]
fn the_layout_files_read_back_the_same() {
    let template = parse(TEMPLATE).unwrap();
    assert!(template.root.is_some() && !template.docks.is_empty());
    round_trip(&template);
    round_trip(&parse(NESTED).unwrap());
    round_trip(
        &parse(
            r#"
[root]
row = [
  { width = 2, tabs = [ { view = "event_list" }, { view = "track_overview" } ] },
  { view = "score" },
]

[[window]]
title = "Sub \"1\""
tabs = [ { view = "mixer" } ]
[window.monitor_placement]
monitor = 2
left_percent = 12.5
top_percent = 0
width_percent = 50
height_percent = 100

[[window]]
view = "song"
[window.monitor_placement]
monitor = "left"
left_percent = 0
top_percent = 0
width_percent = 100
height_percent = 100
"#,
        )
        .unwrap(),
    );
}

/// The shares a mouse drag leaves are arbitrary `f32`s.
#[test]
fn any_share_reads_back_exactly() {
    let mut share = 1.0e-3_f32;
    while share < 1.0e3 {
        round_trip(&Spec {
            root: Some(Node::Row(vec![
                (Node::View(crate::view::dock::ViewKind::EventList), share),
                (Node::View(crate::view::dock::ViewKind::Score), 1.0),
            ])),
            docks: Vec::new(),
        });
        share = f32::from_bits(share.to_bits() + 9973);
    }
}
