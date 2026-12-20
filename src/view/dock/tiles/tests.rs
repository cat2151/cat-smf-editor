use super::*;
use crate::view::dock::Layout;

const SOURCE: &str = include_str!("../../../../config/layout.toml");

fn id() -> egui::Id {
    egui::Id::unique("tiles test")
}

/// `node` with every one-view tabs written as the view, as `to_node` reads them.
fn normalized(node: &Node) -> Node {
    match node {
        Node::Tabs(views) if views.len() == 1 => Node::View(views[0]),
        Node::Row(children) => Node::Row(weighted_normalized(children)),
        Node::Column(children) => Node::Column(weighted_normalized(children)),
        other => other.clone(),
    }
}

fn weighted_normalized(children: &[(Node, f32)]) -> Vec<(Node, f32)> {
    children
        .iter()
        .map(|(child, weight)| (normalized(child), *weight))
        .collect()
}

fn assert_round_trip(node: &Node) {
    let tree = from_node(id(), node);
    assert_eq!(to_node(&tree), Some(normalized(node)), "{node:?}");
    assert_every_pane_in_tabs(&tree);
}

/// Each view sits directly in tabs, which open on their first tab.
fn assert_every_pane_in_tabs(tree: &Tree<ViewKind>) {
    for (id, tile) in tree.tiles.iter() {
        match tile {
            Tile::Pane(view) => {
                let parent = tree.tiles.parent_of(*id).expect("a pane has a parent");
                assert!(
                    matches!(
                        tree.tiles.get(parent),
                        Some(Tile::Container(Container::Tabs(_)))
                    ),
                    "{view:?} outside tabs"
                );
            }
            Tile::Container(Container::Tabs(tabs)) => {
                assert_eq!(tabs.active, tabs.children.first().copied());
            }
            Tile::Container(_) => {}
        }
    }
}

#[test]
fn the_authors_layout_round_trips() {
    let spec = crate::store::layout::parse(SOURCE).unwrap();
    let root = spec.root.expect("the source layout has a root");
    assert!(matches!(root, Node::Row(_)), "{root:?}");
    assert_round_trip(&root);
    assert!(!spec.docks.is_empty());
    for dock in &spec.docks {
        assert_round_trip(&dock.node);
    }
}

#[test]
fn every_built_in_layout_round_trips() {
    for note_mode in [false, true] {
        for split in [false, true] {
            assert_round_trip(&Layout::default_for(note_mode, split).root);
        }
    }
}

#[test]
fn tabs_and_weights_round_trip() {
    let node = Node::Row(vec![
        (
            Node::Tabs(vec![
                ViewKind::EventList,
                ViewKind::TrackOverview,
                ViewKind::PianoRoll,
            ]),
            2.0,
        ),
        (
            Node::Column(vec![
                (Node::View(ViewKind::Score), 3.0),
                (Node::Tabs(vec![ViewKind::Mixer]), 0.5),
                (
                    Node::Row(vec![
                        (Node::View(ViewKind::Song), 1.0),
                        (Node::Tabs(vec![ViewKind::Piano, ViewKind::Keyboard]), 1.5),
                    ]),
                    1.0,
                ),
            ]),
            1.0,
        ),
    ]);
    assert_round_trip(&node);
    assert_round_trip(&Node::Tabs(vec![ViewKind::Score, ViewKind::Help]));
}

/// Weights reach `egui_tiles` as shares, which size the panes.
#[test]
fn weights_become_shares() {
    let node = Node::Row(vec![
        (Node::View(ViewKind::EventList), 2.0),
        (Node::View(ViewKind::Score), 3.0),
    ]);
    let tree = from_node(id(), &node);
    let root = tree.root().unwrap();
    let Some(Tile::Container(Container::Linear(linear))) = tree.tiles.get(root) else {
        panic!("the root is a row");
    };
    assert_eq!(linear.dir, LinearDir::Horizontal);
    let shares: Vec<f32> = linear.children.iter().map(|c| linear.shares[*c]).collect();
    assert_eq!(shares, vec![2.0, 3.0]);
}

/// A split dropped inside tabs reads as tabs of its views, keeping the focus order.
#[test]
fn a_split_inside_tabs_reads_as_its_views() {
    let mut tiles = Tiles::default();
    let score = tiles.insert_pane(ViewKind::Score);
    let roll = tiles.insert_pane(ViewKind::PianoRoll);
    let split = tiles.insert_vertical_tile(vec![score, roll]);
    let list = tiles.insert_pane(ViewKind::EventList);
    let root = tiles.insert_tab_tile(vec![list, split]);
    let tree = Tree::new(id(), root, tiles);
    assert_eq!(
        to_node(&tree),
        Some(Node::Tabs(vec![
            ViewKind::EventList,
            ViewKind::Score,
            ViewKind::PianoRoll,
        ]))
    );
}

#[test]
fn an_empty_tree_has_no_node() {
    assert_eq!(to_node(&Tree::empty(id())), None);
}
