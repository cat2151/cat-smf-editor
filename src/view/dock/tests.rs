use super::*;

fn view(kind: ViewKind, size: f32) -> (Node, f32) {
    (Node::View(kind), size)
}

fn root(root: Node) -> Layout {
    Layout {
        root,
        docks: Vec::new(),
    }
}

#[test]
fn zero_or_negative_size_is_an_error() {
    for size in [0.0, -1.0, f32::NAN] {
        let layout = root(Node::Row(vec![
            view(ViewKind::EventList, 1.0),
            view(ViewKind::Score, size),
        ]));
        assert!(matches!(layout.validate(), Err(Error::Size(_))), "{size}");
    }
    assert_eq!(root(Node::Column(Vec::new())).validate(), Err(Error::Empty));
}

#[test]
fn one_view_lives_in_one_place() {
    let twice = root(Node::Row(vec![
        view(ViewKind::Score, 1.0),
        view(ViewKind::Score, 1.0),
    ]));
    assert_eq!(twice.validate(), Err(Error::Duplicate(ViewKind::Score)));

    let across_hosts = Layout {
        root: Node::View(ViewKind::EventList),
        docks: vec![Dock {
            title: "Sub".into(),
            named: true,
            placement: crate::store::layout::placement::Placement::Desktop([
                0.0, 0.0, 800.0, 600.0,
            ]),
            node: Node::View(ViewKind::EventList),
        }],
    };
    assert_eq!(
        across_hosts.validate(),
        Err(Error::Duplicate(ViewKind::EventList))
    );

    let list_in_a_dock = Layout {
        root: Node::View(ViewKind::Score),
        docks: vec![Dock {
            title: "Sub".into(),
            named: true,
            placement: crate::store::layout::placement::Placement::Desktop([
                0.0, 0.0, 800.0, 600.0,
            ]),
            node: Node::View(ViewKind::EventList),
        }],
    };
    assert_eq!(
        list_in_a_dock.validate(),
        Err(Error::MainOnly(ViewKind::EventList))
    );
}

#[test]
fn views_are_found_by_host() {
    let layout = Layout {
        root: Node::View(ViewKind::EventList),
        docks: vec![Dock {
            title: "Sub".into(),
            named: true,
            placement: crate::store::layout::placement::Placement::Desktop([
                0.0, 0.0, 800.0, 600.0,
            ]),
            node: Node::View(ViewKind::Score),
        }],
    };
    assert_eq!(layout.validate(), Ok(()));
    assert_eq!(layout.host_of(ViewKind::EventList), Some(Host::Root));
    assert_eq!(layout.host_of(ViewKind::Score), Some(Host::Dock(0)));
    assert!(!root(Node::View(ViewKind::EventList)).contains(ViewKind::Score));
}

#[test]
fn focus_moves_depth_first_and_wraps() {
    // Score sits deeper than EventList but comes first in the tree.
    let tree = Node::Row(vec![
        (Node::Column(vec![view(ViewKind::Score, 1.0)]), 1.0),
        view(ViewKind::EventList, 1.0),
    ]);
    assert_eq!(tree.views(), vec![ViewKind::Score, ViewKind::EventList]);
    let step = |current, forward| focus_step(&tree, current, forward);
    assert_eq!(step(None, true), Some(ViewKind::Score));
    assert_eq!(step(None, false), Some(ViewKind::EventList));
    assert_eq!(step(Some(ViewKind::Score), true), Some(ViewKind::EventList));
    assert_eq!(step(Some(ViewKind::EventList), true), Some(ViewKind::Score));
    assert_eq!(
        step(Some(ViewKind::Score), false),
        Some(ViewKind::EventList)
    );
}

#[test]
fn default_matches_the_mode() {
    let note = Layout::default_for(true, false);
    assert_eq!(note.validate(), Ok(()));
    assert_eq!(
        note.root.views(),
        vec![ViewKind::EventList, ViewKind::Score]
    );
    // Two tracks already fill the list, as before.
    assert_eq!(
        Layout::default_for(true, true).root,
        Node::View(ViewKind::EventList)
    );
    assert_eq!(
        Layout::default_for(false, false).root,
        Node::View(ViewKind::EventList)
    );
}

#[test]
fn a_pane_folds_by_its_first_view() {
    let tabs_like = Node::Column(vec![
        view(ViewKind::Mixer, 1.0),
        view(ViewKind::Analysis, 1.0),
    ]);
    let mut collapsed = collapse::Collapsed::default();
    assert!(!collapsed.contains(&tabs_like));
    collapsed.toggle(&tabs_like);
    assert!(collapsed.contains(&tabs_like));
    assert!(collapsed.contains(&Node::View(ViewKind::Mixer)));
    assert!(!collapsed.contains(&Node::View(ViewKind::Analysis)));
    collapsed.toggle(&Node::View(ViewKind::Mixer));
    assert!(!collapsed.contains(&tabs_like));
}
