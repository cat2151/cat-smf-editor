//! A host's pane tree as an `egui_tiles` tree, and back.
use super::{Host, Layout, Node, ViewKind};
use eframe::egui;
use egui_tiles::{Container, Linear, LinearDir, Tabs, Tile, TileId, Tiles, Tree};

#[cfg(test)]
mod tests;

/// The tree of the main window and of each dock window.
pub(crate) struct Trees {
    main: Held,
    docks: Vec<Held>,
}

impl Default for Trees {
    fn default() -> Self {
        Self {
            main: Held::new(egui::Id::unique("main-panes")),
            docks: Vec::new(),
        }
    }
}

impl Trees {
    pub(crate) fn held(&self, host: Host) -> Option<&Held> {
        match host {
            Host::Root => Some(&self.main),
            Host::Dock(index) => self.docks.get(index),
        }
    }

    pub(crate) fn held_mut(&mut self, host: Host) -> &mut Held {
        match host {
            Host::Root => &mut self.main,
            Host::Dock(index) => {
                while self.docks.len() <= index {
                    // Each window's tree has its own id: tiles of the same number in two trees
                    // would otherwise share their widget ids.
                    let id = egui::Id::unique(("dock-panes", self.docks.len()));
                    self.docks.push(Held::new(id));
                }
                &mut self.docks[index]
            }
        }
    }

    /// What the tree of `host` shows, see [`Held::current`].
    pub(crate) fn current(&self, host: Host, generation: u64, node: &Node) -> Option<&Node> {
        self.held(host)?.current(generation, node)
    }

    /// The window trees that are still the trees of `written` from read `generation`.
    fn current_helds<'a>(
        &'a self,
        generation: u64,
        written: &'a Layout,
    ) -> impl Iterator<Item = Host> + 'a {
        written
            .hosts()
            .filter(move |(host, node)| self.current(*host, generation, node).is_some())
            .map(|(host, _)| host)
    }

    /// The tab of the group `views` in front, as last drawn or chosen since.
    pub(crate) fn front(
        &self,
        generation: u64,
        written: &Layout,
        views: &[ViewKind],
    ) -> Option<ViewKind> {
        self.current_helds(generation, written).find_map(|host| {
            self.held(host)?
                .fronts
                .iter()
                .find(|view| views.contains(view))
                .copied()
        })
    }

    /// Brings `view` of the group `views` to the front; it shows from the next draw.
    pub(crate) fn bring(
        &mut self,
        generation: u64,
        written: &Layout,
        views: &[ViewKind],
        view: ViewKind,
    ) {
        let Some(host) = self.current_helds(generation, written).find(|host| {
            self.held(*host)
                .and_then(|held| held.shown.as_ref())
                .is_some_and(|node| node.views().contains(&view))
        }) else {
            return;
        };
        let fronts = &mut self.held_mut(host).fronts;
        fronts.retain(|front| !views.contains(front));
        fronts.push(view);
    }
}

/// One window's tree as the mouse arranged it. It is built again from the layout only when
/// the layout file was read again or the layout it came from changed, so the arrangement lasts
/// until then.
pub(crate) struct Held {
    id: egui::Id,
    /// The read of the layout file and the layout the tree was built from.
    source: Option<(u64, Node)>,
    tree: Tree<ViewKind>,
    /// What the tree shows, read once per draw.
    shown: Option<Node>,
    /// The tab in front of each group of several tabs: the tree's active tabs as last drawn,
    /// and tabs chosen since, which the tree takes on at the next draw.
    fronts: Vec<ViewKind>,
    /// The focused view at the last draw.
    pub(crate) seen: Option<ViewKind>,
}

impl Held {
    fn new(id: egui::Id) -> Self {
        Self {
            id,
            source: None,
            tree: Tree::empty(id),
            shown: None,
            fronts: Vec::new(),
            seen: None,
        }
    }

    /// The layout the tree shows, while it is still the tree of `node` from read `generation`.
    pub(crate) fn current(&self, generation: u64, node: &Node) -> Option<&Node> {
        let (read, source) = self.source.as_ref()?;
        (*read == generation && source == node)
            .then_some(self.shown.as_ref())
            .flatten()
    }

    /// Takes the tree out to draw it, built again first when it is not the tree of `node`
    /// from read `generation`. `put` returns it.
    pub(crate) fn take(&mut self, generation: u64, node: &Node) -> Tree<ViewKind> {
        if self.current(generation, node).is_none() {
            self.source = Some((generation, node.clone()));
            self.tree = from_node(self.id, node);
            self.shown = Some(node.clone());
            self.fronts = fronts(&self.tree);
        }
        std::mem::replace(&mut self.tree, Tree::empty(self.id))
    }

    /// Returns the tree drawn with the tabs `drawn` in front. A tab the mouse brought to the
    /// front stays there; otherwise a tab chosen while the tree was out comes to the front.
    pub(crate) fn put(&mut self, mut tree: Tree<ViewKind>, drawn: &[ViewKind]) {
        for group in groups(&tree) {
            let active = group.active(&tree);
            if active.is_some_and(|view| !drawn.contains(&view)) {
                continue;
            }
            if let Some(chosen) = self.fronts.iter().find(|v| group.views().contains(v)) {
                group.bring(&mut tree, *chosen);
            }
        }
        if let Some(node) = to_node(&tree) {
            self.shown = Some(node);
        }
        self.fronts = fronts(&tree);
        self.tree = tree;
    }

    #[cfg(test)]
    pub(crate) fn tree(&self) -> &Tree<ViewKind> {
        &self.tree
    }
}

/// Tabs holding several views and nothing else.
pub(crate) struct Group {
    pub(crate) tile: TileId,
    /// Each tab with its view, in tab order.
    pub(crate) tabs: Vec<(TileId, ViewKind)>,
}

impl Group {
    pub(crate) fn views(&self) -> Vec<ViewKind> {
        self.tabs.iter().map(|(_, view)| *view).collect()
    }

    /// The view in front.
    pub(crate) fn active(&self, tree: &Tree<ViewKind>) -> Option<ViewKind> {
        let Some(Container::Tabs(tabs)) = tree.tiles.get_container(self.tile) else {
            return None;
        };
        let active = tabs.next_active(&tree.tiles)?;
        self.tabs
            .iter()
            .find(|(tab, _)| *tab == active)
            .map(|(_, view)| *view)
    }

    pub(crate) fn bring(&self, tree: &mut Tree<ViewKind>, view: ViewKind) {
        let Some((tab, _)) = self.tabs.iter().find(|(_, v)| *v == view) else {
            return;
        };
        if let Some(Tile::Container(Container::Tabs(tabs))) = tree.tiles.get_mut(self.tile) {
            tabs.set_active(*tab);
        }
    }
}

/// The groups of several tabs in `tree`.
pub(crate) fn groups(tree: &Tree<ViewKind>) -> Vec<Group> {
    tree.tiles
        .iter()
        .filter_map(|(id, tile)| match tile {
            Tile::Container(Container::Tabs(tabs)) if tabs.children.len() > 1 => {
                let panes: Vec<(TileId, ViewKind)> = tabs
                    .children
                    .iter()
                    .filter_map(|child| Some((*child, *tree.tiles.get_pane(child)?)))
                    .collect();
                (panes.len() == tabs.children.len()).then_some(Group {
                    tile: *id,
                    tabs: panes,
                })
            }
            _ => None,
        })
        .collect()
}

/// The view in front of each group of several tabs.
pub(crate) fn fronts(tree: &Tree<ViewKind>) -> Vec<ViewKind> {
    groups(tree)
        .iter()
        .filter_map(|group| group.active(tree))
        .collect()
}

/// The tree that draws `node`. Every view gets a tab bar, its own unless it already sits in
/// tabs, since a tab is what the mouse drags; each group of tabs opens on its first tab.
pub(crate) fn from_node(id: egui::Id, node: &Node) -> Tree<ViewKind> {
    let mut tiles = Tiles::default();
    let root = insert(&mut tiles, node);
    Tree::new(id, root, tiles)
}

fn insert(tiles: &mut Tiles<ViewKind>, node: &Node) -> TileId {
    match node {
        Node::View(view) => {
            let pane = tiles.insert_pane(*view);
            tiles.insert_tab_tile(vec![pane])
        }
        Node::Tabs(views) => {
            let panes = views.iter().map(|view| tiles.insert_pane(*view)).collect();
            tiles.insert_container(Tabs::new(panes))
        }
        Node::Row(children) => insert_linear(tiles, LinearDir::Horizontal, children),
        Node::Column(children) => insert_linear(tiles, LinearDir::Vertical, children),
    }
}

fn insert_linear(tiles: &mut Tiles<ViewKind>, dir: LinearDir, children: &[(Node, f32)]) -> TileId {
    let ids: Vec<TileId> = children
        .iter()
        .map(|(child, _)| insert(tiles, child))
        .collect();
    let mut linear = Linear::new(dir, ids.clone());
    for (id, (_, weight)) in ids.into_iter().zip(children) {
        linear.shares.set_share(id, *weight);
    }
    tiles.insert_container(linear)
}

/// The layout the tree shows now. A tab bar holding one view reads as that view. Tabs that
/// hold a split, which `Node` cannot express, read as tabs of every view inside in order.
/// `None` for an empty tree.
pub(crate) fn to_node(tree: &Tree<ViewKind>) -> Option<Node> {
    read(&tree.tiles, tree.root()?)
}

fn read(tiles: &Tiles<ViewKind>, id: TileId) -> Option<Node> {
    Some(match tiles.get(id)? {
        Tile::Pane(view) => Node::View(*view),
        Tile::Container(Container::Tabs(tabs)) => {
            let children: Vec<Node> = tabs
                .children
                .iter()
                .filter_map(|child| read(tiles, *child))
                .collect();
            match <[Node; 1]>::try_from(children) {
                Ok([only]) => only,
                Err(children) if children.is_empty() => return None,
                Err(children) => Node::Tabs(children.iter().flat_map(Node::views).collect()),
            }
        }
        Tile::Container(Container::Linear(linear)) => {
            let children = weighted(tiles, &linear.children, |child| linear.shares[child])?;
            match linear.dir {
                LinearDir::Horizontal => Node::Row(children),
                LinearDir::Vertical => Node::Column(children),
            }
        }
        Tile::Container(Container::Grid(grid)) => {
            let ids: Vec<TileId> = grid.children().copied().collect();
            Node::Row(weighted(tiles, &ids, |_| 1.0)?)
        }
    })
}

/// The children that hold a view, each with its weight; `None` when none does.
fn weighted(
    tiles: &Tiles<ViewKind>,
    ids: &[TileId],
    weight: impl Fn(TileId) -> f32,
) -> Option<Vec<(Node, f32)>> {
    let children: Vec<(Node, f32)> = ids
        .iter()
        .filter_map(|id| Some((read(tiles, *id)?, weight(*id))))
        .collect();
    (!children.is_empty()).then_some(children)
}
