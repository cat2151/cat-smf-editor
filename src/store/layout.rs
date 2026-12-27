//! `layout.toml`: which view sits in which pane. Re-read whenever the file changes; the app never
//! writes back to it. A layout kept from the list of layouts goes to its own file beside the
//! history, and whichever of the two was saved last is in use.
use crate::view::dock::{Dock, Layout, Node, ViewKind};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

#[cfg(test)]
const TEMPLATE: &str = include_str!("../../config/layout.toml");
pub(crate) mod history;
pub(crate) mod location;
pub(crate) mod monitors;
pub(crate) mod placement;
pub(crate) mod presets;
mod runtime;
mod write;
use placement::{MonitorPlacement, Placement, Resolved};
#[cfg(test)]
pub(crate) use runtime::poll;
pub(crate) use runtime::{archive_in_use, update};
pub(crate) const POLL: Duration = Duration::from_millis(500);
/// The layout kept last from the list, in the local directory.
pub(crate) const KEPT: &str = "layout-auto.toml";
/// The directory of layouts put aside, in the local directory.
pub(crate) const HISTORY: &str = "layouts";

/// The panes as written in the file. Without a root tree the main window keeps the built-in
/// look, which depends on the edit mode.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Spec {
    pub root: Option<Node>,
    pub docks: Vec<Dock>,
}

impl Spec {
    pub(crate) fn resolve(&self, note_mode: bool, split: bool) -> Layout {
        let mut layout = Layout::default_for(note_mode, split);
        if let Some(root) = &self.root {
            layout.root = root.clone();
        }
        layout.docks = self.docks.clone();
        layout
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    root: Option<Tree>,
    #[serde(default)]
    window: Vec<Window>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Tree {
    view: Option<ViewKind>,
    row: Option<Vec<Child>>,
    column: Option<Vec<Child>>,
    tabs: Option<Vec<Tab>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Child {
    view: Option<ViewKind>,
    row: Option<Vec<Child>>,
    column: Option<Vec<Child>>,
    tabs: Option<Vec<Tab>>,
    /// Share of a `row`.
    width: Option<f32>,
    /// Share of a `column`.
    height: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    title: Option<String>,
    rect: Option<[f32; 4]>,
    monitor_placement: Option<MonitorPlacement>,
    view: Option<ViewKind>,
    row: Option<Vec<Child>>,
    column: Option<Vec<Child>>,
    tabs: Option<Vec<Tab>>,
}

/// A tab holds one view and nothing else, so unknown keys such as `row` or `width` are errors.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tab {
    view: ViewKind,
}

fn node(
    view: Option<ViewKind>,
    row: Option<Vec<Child>>,
    column: Option<Vec<Child>>,
    tabs: Option<Vec<Tab>>,
) -> Result<Option<Node>, String> {
    let children = |list: Vec<Child>, in_row: bool| -> Result<Vec<(Node, f32)>, String> {
        list.into_iter()
            .map(|child| {
                let (share, other) = if in_row {
                    (child.width, child.height)
                } else {
                    (child.height, child.width)
                };
                if other.is_some() {
                    return Err(if in_row {
                        "a pane in a `row` takes `width`, not `height`".to_owned()
                    } else {
                        "a pane in a `column` takes `height`, not `width`".to_owned()
                    });
                }
                let size = share.unwrap_or(1.0);
                node(child.view, child.row, child.column, child.tabs)?
                    .map(|node| (node, size))
                    .ok_or_else(|| {
                        "a pane needs one of `view`, `row`, `column` or `tabs`".to_owned()
                    })
            })
            .collect()
    };
    match (view, row, column, tabs) {
        (None, None, None, None) => Ok(None),
        (Some(view), None, None, None) => Ok(Some(Node::View(view))),
        (None, Some(row), None, None) => Ok(Some(Node::Row(children(row, true)?))),
        (None, None, Some(column), None) => Ok(Some(Node::Column(children(column, false)?))),
        (None, None, None, Some(tabs)) if tabs.is_empty() => {
            Err("`tabs` needs at least one view".to_owned())
        }
        (None, None, None, Some(tabs)) => {
            Ok(Some(Node::Tabs(tabs.into_iter().map(|t| t.view).collect())))
        }
        _ => Err("use only one of `view`, `row`, `column` and `tabs` in a pane".to_owned()),
    }
}

pub(crate) fn parse(text: &str) -> Result<Spec, String> {
    build(toml::from_str(text).map_err(|e| e.to_string())?)
}

fn build(file: File) -> Result<Spec, String> {
    let root = file.root.unwrap_or_default();
    let root = node(root.view, root.row, root.column, root.tabs)?;
    let docks = file
        .window
        .into_iter()
        .map(|window| {
            let node = node(window.view, window.row, window.column, window.tabs)?
                .ok_or_else(|| "window has no panes".to_owned())?;
            let named = window.title.is_some();
            let title = window.title.unwrap_or_else(|| window_title(&node));
            let placement = match (window.rect, window.monitor_placement) {
                (Some(rect), None) => {
                    let [x, y, width, height] = rect;
                    if ![x, y, width, height].iter().all(|n| n.is_finite())
                        || width <= 0.0
                        || height <= 0.0
                    {
                        return Err(format!(
                            "window `{title}`: rect requires finite x/y and positive width/height"
                        ));
                    }
                    Placement::Desktop(rect)
                }
                (None, Some(placement)) => {
                    placement
                        .validate()
                        .map_err(|e| format!("window `{title}`: {e}"))?;
                    Placement::Monitor(placement)
                }
                _ => {
                    return Err(format!(
                        "window `{title}` needs exactly one of rect or monitor_placement"
                    ));
                }
            };
            Ok(Dock {
                title,
                named,
                placement,
                node,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let spec = Spec { root, docks };
    let mut titles = std::collections::HashSet::new();
    for dock in &spec.docks {
        if dock.title == "cat-smf-editor" || !titles.insert(&dock.title) {
            return Err(format!("duplicate window title: {}", dock.title));
        }
    }
    // The built-in root holds every view it can show, so a file without a root tree must not
    // place those views in a dock window either.
    spec.resolve(true, false)
        .validate()
        .map_err(|e| e.to_string())?;
    Ok(spec)
}

/// The layout in use, the file it came from and the last read failure. Of `layout.toml` and
/// the kept layout the app writes, the one saved last is in use.
#[derive(Default)]
pub(crate) struct Watch {
    path: Option<PathBuf>,
    /// Holds the kept layout and the history of layouts put aside.
    local: Option<PathBuf>,
    /// Of `path` and the kept layout.
    modified: (Option<SystemTime>, Option<SystemTime>),
    /// The file `candidate` was read from.
    source: Option<PathBuf>,
    checked: Option<Instant>,
    pub spec: Spec,
    pub error: Option<String>,
    pub resolved: Vec<Option<Resolved>>,
    /// Counts the reads of the file that changed the layout in use, a save of the same text
    /// included.
    pub generation: u64,
    candidate: Option<Spec>,
}

impl Watch {
    /// Read only: a missing file means the built-in layout, never an auto-generated copy.
    #[cfg(test)]
    pub(crate) fn open(directory: &Path) -> Self {
        Self::at(directory.join("layout.toml"), directory)
    }

    /// `local` holds the kept layout and the history.
    pub(crate) fn at(path: PathBuf, local: &Path) -> Self {
        let mut watch = Self {
            path: Some(path),
            local: Some(local.to_owned()),
            ..Self::default()
        };
        watch.reload();
        watch
    }

    fn kept(&self) -> Option<PathBuf> {
        Some(self.local.as_ref()?.join(KEPT))
    }

    /// The directory of layouts put aside; `None` when the app writes nothing.
    pub(crate) fn history(&self) -> Option<PathBuf> {
        Some(self.local.as_ref()?.join(HISTORY))
    }

    /// Puts `spec` into the history unless it already holds the same layout.
    pub(crate) fn archive(&self, spec: &Spec) -> Result<(), String> {
        match self.history() {
            Some(directory) => history::save(&directory, spec),
            None => Ok(()),
        }
    }

    /// Writes `spec` as the layout to start with, until `layout.toml` is saved after it. The
    /// layout in use stays as shown. Without a directory to write it in nothing is kept.
    pub(crate) fn keep(&mut self, spec: &Spec) -> Result<(), String> {
        let Some(kept) = self.kept() else {
            return Err(format!("no directory to keep {KEPT} in"));
        };
        let at = |error: std::io::Error| format!("{}: {error}", kept.display());
        std::fs::create_dir_all(kept.parent().unwrap()).map_err(at)?;
        history::publish(&kept, &write::write(spec), |temporary| {
            std::fs::rename(temporary, &kept)
        })
        .map_err(at)?;
        // The layout in use is already the one written, so the next poll must not read it again.
        self.modified.1 = Some(
            std::fs::metadata(&kept)
                .and_then(|m| m.modified())
                .map_err(at)?,
        );
        Ok(())
    }

    pub(crate) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub(crate) fn watching(&self) -> bool {
        self.path.is_some()
    }

    /// `poll` would look at the files.
    pub(crate) fn due(&self, now: Instant) -> bool {
        self.path.is_some() && !self.checked.is_some_and(|at| now - at < POLL)
    }

    /// Re-reads the files when a modification time changed, at most once per `POLL`.
    pub(crate) fn poll(&mut self, now: Instant) {
        if !self.due(now) {
            return;
        }
        self.checked = Some(now);
        self.reload();
        if self.candidate.as_ref().is_some_and(|s| {
            s.docks
                .iter()
                .any(|d| matches!(d.placement, Placement::Monitor(_)))
        }) {
            self.resolve_candidate();
        }
    }

    fn reload(&mut self) {
        let Some(written) = self.path.clone() else {
            return;
        };
        let kept = self.kept();
        let modified = |path: &Path| match std::fs::metadata(path).and_then(|m| m.modified()) {
            Ok(modified) => Ok(Some(modified)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("{}: {error}", path.display())),
        };
        let modified = modified(&written).and_then(|by_hand| {
            Ok((
                by_hand,
                kept.as_deref().map(modified).transpose()?.flatten(),
            ))
        });
        let modified = match modified {
            Ok(modified) => modified,
            Err(error) => {
                self.candidate = None;
                self.modified = Default::default();
                self.error = Some(error);
                return;
            }
        };
        if modified == self.modified {
            return;
        }
        self.modified = modified;
        let path = match (modified, kept) {
            ((by_hand, Some(at)), Some(kept)) if by_hand.is_none_or(|by_hand| at > by_hand) => kept,
            ((Some(_), _), _) => written,
            ((None, _), _) => {
                self.spec = Spec::default();
                self.generation += 1;
                self.resolved.clear();
                self.candidate = None;
                self.source = None;
                self.error = None;
                return;
            }
        };
        self.source = Some(path.clone());
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| parse(&text))
        {
            Ok(spec) => {
                self.candidate = Some(spec);
                if self.resolve_candidate() {
                    self.generation += 1;
                }
            }
            Err(error) => {
                self.candidate = None;
                self.error = Some(format!("{}: {error}", path.display()));
            }
        }
    }

    /// Puts `spec` in use without touching the file, as if the file had just been read with it.
    /// On a placement error the layout in use stays.
    pub(crate) fn show(&mut self, spec: Spec) -> Result<(), String> {
        self.resolved = resolve(&spec)?;
        self.spec = spec.clone();
        // A monitor placement is placed again on each poll from the candidate.
        self.candidate = Some(spec);
        self.generation += 1;
        Ok(())
    }

    /// `true` when the candidate became the layout in use.
    fn resolve_candidate(&mut self) -> bool {
        let Some(spec) = &self.candidate else {
            return false;
        };
        match resolve(spec) {
            Ok(resolved) => {
                self.spec = spec.clone();
                self.resolved = resolved;
                self.error = None;
                true
            }
            Err(error) => {
                let source = self.source.as_ref().or(self.path.as_ref()).unwrap();
                self.error = Some(format!("{}: {error}", source.display()));
                false
            }
        }
    }
}

fn resolve(spec: &Spec) -> Result<Vec<Option<Resolved>>, String> {
    let screens = if spec
        .docks
        .iter()
        .any(|d| matches!(d.placement, Placement::Monitor(_)))
    {
        monitors::enumerate()?
    } else {
        Vec::new()
    };
    spec.docks
        .iter()
        .map(|dock| match &dock.placement {
            Placement::Desktop(_) => Ok(None),
            Placement::Monitor(placement) => placement
                .resolve(&screens)
                .map(Some)
                .map_err(|e| format!("window `{}`: {e}", dock.title)),
        })
        .collect()
}

/// The title of a window the file does not name: the views it holds.
pub(crate) fn window_title(node: &Node) -> String {
    let mut title = "cat-smf-editor".to_owned();
    for view in node.views() {
        title.push_str(" · ");
        title.push_str(view.name());
    }
    title
}

#[cfg(test)]
pub(crate) mod tests;
