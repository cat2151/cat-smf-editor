//! The list of layouts to go back to, in its own window. Choosing a row shows its layout at
//! once without writing any file; Enter keeps it, and Escape or the window's × brings back the
//! layout from before the list opened, the arrangement the mouse made included. A row from the
//! history can be named and pinned, which changes its file and nothing on screen.
use super::focus;
use crate::app::App;
use crate::store::layout::{Spec, history, presets};
use crate::view::presentation;
use cat_smf_editor::i18n::t;
use eframe::egui;
use std::path::{Path, PathBuf};

mod view;

#[cfg(test)]
mod tests;

/// The layout from before the list opened.
const ORIGINAL_ROW: usize = 0;

#[derive(Default)]
pub(crate) struct Picker(Option<Session>);

/// A layout the list offers below the one from before it opened.
pub(crate) struct Row {
    pub label: String,
    /// Why the layout cannot be read; the row shows it and cannot be kept.
    pub spec: Result<Spec, String>,
    /// The history file the row comes from, which can be named and pinned.
    pub entry: Option<history::Entry>,
}

struct Session {
    /// The window's title, naming which list this is.
    title: &'static str,
    original: Spec,
    rows: Vec<Row>,
    selected: usize,
    /// The selected row's layout could not be shown, so Enter keeps the list open.
    error: Option<String>,
    /// Where the rows from the history come from.
    history: Option<PathBuf>,
    naming: Option<Naming>,
}

/// The name being typed for the selected row.
struct Naming {
    draft: String,
    focus: bool,
}

enum Action {
    Select(usize),
    Confirm,
    Cancel,
    EditName,
    SaveName,
    CancelName,
    TogglePin(usize),
    None,
}

pub(crate) fn viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("layout-picker")
}

impl Picker {
    pub(crate) fn active(&self) -> bool {
        self.0.is_some()
    }

    /// The open list's title.
    pub(crate) fn title(&self) -> Option<&'static str> {
        self.0.as_ref().map(|session| session.title)
    }
}

/// Opens the list titled `title` over the layout in use.
pub(crate) fn open(a: &mut App, title: &'static str, rows: Vec<Row>) {
    a.layout_picker.0 = Some(Session {
        title,
        original: focus::in_use(a),
        rows,
        selected: ORIGINAL_ROW,
        error: None,
        history: None,
        naming: None,
    });
}

/// Opens the list with the built-in layout and then the history.
pub(crate) fn open_history(a: &mut App) {
    let directory = a.layout.history();
    open(a, t("layout_history"), history_rows(directory.as_deref()));
    if let Some(session) = a.layout_picker.0.as_mut() {
        session.history = directory;
    }
}

/// The built-in layout, then the history: pinned first, each group newest first.
fn history_rows(directory: Option<&Path>) -> Vec<Row> {
    let mut rows = vec![Row {
        label: t("layout_history_default").into(),
        spec: Ok(Spec::default()),
        entry: None,
    }];
    let Some(directory) = directory else {
        return rows;
    };
    match history::entries(directory) {
        Ok(entries) => rows.extend(entries.into_iter().map(|entry| {
            Row {
                label: entry.name().unwrap_or(&entry.stamp).to_owned(),
                spec: entry
                    .snapshot
                    .as_ref()
                    .map(|snapshot| snapshot.spec.clone())
                    .map_err(Clone::clone),
                entry: Some(entry),
            }
        })),
        Err(error) => rows.push(Row {
            label: directory.display().to_string(),
            spec: Err(error),
            entry: None,
        }),
    }
    rows
}

/// Opens the list with the presets of `layout-presets.toml`.
pub(crate) fn open_presets(a: &mut App) {
    open(a, t("layout_presets"), preset_rows(presets::load()));
}

/// One row per preset; a file that does not read is one row showing why.
pub(crate) fn preset_rows(presets: Result<Vec<presets::Preset>, String>) -> Vec<Row> {
    match presets {
        Ok(presets) => presets
            .into_iter()
            .map(|preset| Row {
                label: preset.name,
                spec: preset.spec,
                entry: None,
            })
            .collect(),
        Err(error) => vec![Row {
            label: presets::FILE.into(),
            spec: Err(error),
            entry: None,
        }],
    }
}

impl Session {
    fn row(&self, index: usize) -> Option<&Row> {
        self.rows.get(index.checked_sub(ORIGINAL_ROW + 1)?)
    }

    /// The history file holding the layout from before the list opened, if any.
    fn original_entry(&self) -> Option<&history::Entry> {
        self.rows
            .iter()
            .filter(|row| row.spec.as_ref() == Ok(&self.original))
            .find_map(|row| row.entry.as_ref())
    }

    /// The history file the selected row names or pins; `None` when it cannot be read.
    fn selected_entry(&self) -> Option<&history::Entry> {
        let entry = match self.selected {
            ORIGINAL_ROW => self.original_entry(),
            index => self.row(index)?.entry.as_ref(),
        };
        entry.filter(|entry| entry.snapshot.is_ok())
    }

    fn can_name(&self) -> bool {
        (self.selected == ORIGINAL_ROW && self.history.is_some()) || self.selected_entry().is_some()
    }

    fn pinnable(&self, index: usize) -> bool {
        self.row(index)
            .and_then(|row| row.entry.as_ref())
            .is_some_and(|entry| entry.snapshot.is_ok())
    }

    /// Writes the typed name into the selected row's file; the list stays on that row.
    fn save_name(&mut self) -> Result<(), String> {
        let (Some(directory), Some(naming)) = (self.history.clone(), self.naming.as_ref()) else {
            return Ok(());
        };
        let name = naming.draft.trim();
        match self.selected_entry() {
            Some(entry) if entry.name().unwrap_or_default() == name => Ok(()),
            Some(entry) => history::rename(&directory, entry, name),
            None if name.is_empty() => Ok(()),
            None => history::name(&directory, &self.original, name),
        }
    }

    fn toggle_pin(&self, index: usize) -> Result<(), String> {
        let (Some(directory), Some(entry)) = (
            self.history.as_deref(),
            self.row(index).and_then(|row| row.entry.as_ref()),
        ) else {
            return Ok(());
        };
        history::set_pinned(directory, entry, !entry.pinned())
    }

    /// Reads the history again after a file changed, staying on the selected file. `false`
    /// when that file is gone and the list went back to the layout from before it opened.
    fn reload(&mut self) -> bool {
        let Some(directory) = self.history.clone() else {
            return true;
        };
        let stamp = self
            .row(self.selected)
            .and_then(|row| row.entry.as_ref())
            .map(|entry| entry.stamp.clone());
        self.rows = history_rows(Some(&directory));
        let Some(stamp) = stamp else {
            return true;
        };
        match self
            .rows
            .iter()
            .position(|row| row.entry.as_ref().is_some_and(|entry| entry.stamp == stamp))
        {
            Some(index) => {
                self.selected = index + ORIGINAL_ROW + 1;
                true
            }
            None => {
                self.selected = ORIGINAL_ROW;
                false
            }
        }
    }
}

fn select(a: &mut App, index: usize) {
    let Some(session) = a.layout_picker.0.as_mut() else {
        return;
    };
    if index == session.selected || index > session.rows.len() {
        return;
    }
    session.selected = index;
    let spec = match session.row(index) {
        None => Ok(session.original.clone()),
        Some(row) => row.spec.clone(),
    };
    session.error = spec.and_then(|spec| a.layout.show(spec)).err();
}

/// Closes the list, bringing back the layout from before it opened.
pub(crate) fn cancel(a: &mut App) {
    let Some(session) = a.layout_picker.0.take() else {
        return;
    };
    if session.selected != ORIGINAL_ROW {
        // The layout was in use when the list opened, so only a monitor that went away since
        // fails here; the layout shown then stays.
        let _ = a.layout.show(session.original);
    }
}

/// Keeps the selected layout for the next start, first putting the one from before the list
/// opened into the history. When that fails the list stays open and Escape still brings it back.
fn confirm(a: &mut App) {
    let Some(session) = a.layout_picker.0.as_ref() else {
        return;
    };
    if session.error.is_some() {
        return;
    }
    let original = session.original.clone();
    let chosen = match session.row(session.selected) {
        None => Ok(original.clone()),
        Some(row) => row.spec.clone(),
    };
    let result = chosen.and_then(|chosen| {
        a.layout.archive(&original)?;
        a.layout.keep(&chosen)
    });
    match result {
        Ok(()) => a.layout_picker.0 = None,
        Err(error) => {
            if let Some(session) = a.layout_picker.0.as_mut() {
                session.error = Some(error);
            }
        }
    }
}

/// Runs a change to the history's files, then lists them again. A failure shows in red.
fn change_history(a: &mut App, change: impl FnOnce(&mut Session) -> Result<(), String>) {
    let Some(session) = a.layout_picker.0.as_mut() else {
        return;
    };
    let result = change(session);
    let stayed = session.reload();
    match result {
        Ok(()) => {
            session.naming = None;
            session.error = None;
        }
        Err(error) => session.error = Some(error),
    }
    if !stayed {
        let original = session.original.clone();
        // The layout was in use when the list opened, so only a monitor that went away since
        // fails here.
        let _ = a.layout.show(original);
    }
}

pub(crate) fn show(a: &mut App, ctx: &egui::Context) {
    if !a.layout_picker.active() {
        return;
    }
    match window(a, ctx).unwrap_or(Action::None) {
        Action::Select(index) => select(a, index),
        Action::Confirm => confirm(a),
        Action::Cancel => cancel(a),
        Action::EditName => {
            if let Some(session) = a.layout_picker.0.as_mut() {
                let draft = session
                    .selected_entry()
                    .and_then(history::Entry::name)
                    .unwrap_or_default()
                    .to_owned();
                session.naming = Some(Naming { draft, focus: true });
            }
        }
        Action::SaveName => change_history(a, Session::save_name),
        Action::CancelName => {
            if let Some(session) = a.layout_picker.0.as_mut() {
                session.naming = None;
            }
        }
        Action::TogglePin(index) => change_history(a, |session| session.toggle_pin(index)),
        Action::None => {}
    }
}

/// What the list's window asks for; `None` while the window is hidden.
fn window(a: &mut App, ctx: &egui::Context) -> Option<Action> {
    let title = a.layout_picker.title()?;
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([350.0, 360.0]);
    presentation::Native::LayoutPicker.show(a, ctx, viewport(), builder, |a, ui, class| {
        if class == egui::ViewportClass::EmbeddedWindow {
            // The list needs a window of its own to leave the panes in view.
            return Action::Cancel;
        }
        let ctx = &ui.ctx().clone();
        let input = crate::view::modal::begin(a, ctx);
        let action = match &mut a.layout_picker.0 {
            Some(session) => {
                egui::CentralPanel::default()
                    .show(ui, |ui| session.list(ui))
                    .inner
            }
            None => Action::None,
        };
        crate::view::modal::end(a, ctx, input);
        if crate::view::alt_f4::closes(ctx) {
            Action::Cancel
        } else {
            action
        }
    })
}
