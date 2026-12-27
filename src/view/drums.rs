//! Track-local 4 × 16 grid with GM notes and independent instrument rows.
use crate::app::App;
use cat_smf_editor::i18n::t;
use cat_smf_editor::message;
use cat_smf_editor::{
    patch_reference::PatchReference,
    score::{
        drums,
        instrument::{Patch, ResolvedLayer},
    },
};
use eframe::egui::{self, Key};
mod catalog;
#[cfg(test)]
mod catalog_tests;
pub(crate) mod commands;
mod grid;
pub(crate) mod kit;
#[cfg(test)]
mod kit_edit_tests;
#[cfg(test)]
mod kit_native_tests;
#[cfg(test)]
mod layout_tests;
pub(crate) mod melody;
#[cfg(test)]
mod melody_gesture_tests;
#[cfg(test)]
mod melody_open_tests;
#[cfg(test)]
mod melody_rows_tests;
#[cfg(test)]
mod melody_tests;
#[cfg(test)]
mod melody_view_tests;
#[cfg(test)]
mod mute_tests;
#[cfg(test)]
mod native_tests;
#[cfg(test)]
mod pane_focus_tests;
#[cfg(test)]
mod pane_tests;
#[cfg(test)]
mod parity_tests;
mod pattern;
mod presentation;
pub(crate) use presentation::{
    close, dismiss, display, follow, is_open, open, reconcile, take_keys,
};
pub(crate) mod playback;
mod surface;
#[cfg(test)]
pub(crate) mod tests;
mod title;
#[cfg(test)]
mod value_tests;
mod values;
mod widgets;
mod window;

#[derive(Default)]
pub struct State {
    pub(crate) kit: kit::State,
    melody: melody::State,
    target: Option<presentation::Target>,
    /// Explicit Escape keeps a placed pane closed until the next navigation/open action.
    dismissed: bool,
    pub(super) confirm_create: bool,
    row: usize,
    field: usize,
    page: u64,
    first: u64,
    last: u64,
    all_tracks: bool,
    loop_enabled: bool,
    owned_range: Option<(u64, u64)>,
    pub(super) input: Option<Input>,
    catalog: Option<[Vec<PatchReference>; 4]>,
    error: Option<String>,
}

/// How far this frame's wheel events turned vertically, in their own units; only the sign is used.
pub(crate) fn wheel_y(i: &egui::InputState) -> f32 {
    i.events
        .iter()
        .map(|e| match e {
            egui::Event::MouseWheel { delta, .. } => delta.y,
            _ => 0.0,
        })
        .sum()
}

pub fn add_track(app: &mut App) {
    if let Err(error) = create_track(app) {
        app.load_error = Some(error);
    }
}

fn create_track(app: &mut App) -> Result<(), String> {
    create_track_with(app, prepare)
}

fn create_track_with(
    app: &mut App,
    prepare: impl FnOnce(&mut App) -> Result<(Patch, Catalog), String>,
) -> Result<(), String> {
    let mut music = app.loaded.as_ref().ok_or(message::no_song())?.music.clone();
    drums::tick(music.division, 0)?;
    if music.tracks.len() >= 32767 {
        return Err(message::too_many_smf_tracks().into());
    }
    let (patch, catalog) = prepare(app)?;
    let mut source = cat_smf_editor::model::Track {
        events: vec![cat_smf_editor::model::Event {
            tick: 0,
            delta: 0,
            status: 0xff,
            meta_type: 3,
            data: b"Drums".to_vec(),
        }],
    };
    cat_smf_editor::score::instrument::write(
        &mut source,
        &patch,
        &mut app
            .patch_roots
            .lookup(app.player_selection.executable.clone()),
    )?;
    music.tracks.push(source);
    if music.format == 0 {
        music.format = 1;
    }
    let track = music.tracks.len() - 1;
    crate::play::transport::stop(app);
    app.edit_music(|m| {
        *m = music;
        Ok(())
    })?;
    app.loaded.as_mut().unwrap().patches.push(patch);
    app.select_track(track);
    open(app);
    app.drum_editor.catalog = Some(catalog);
    Ok(())
}
pub(super) enum Input {
    Note { text: String, focus: bool },
    Velocity { text: String, focus: bool },
    Level { text: String, focus: bool },
    Swing { text: String, focus: bool },
}

fn needs_track(app: &App) -> bool {
    app.loaded.as_ref().is_some_and(|loaded| {
        !loaded.patches[app.track].sequencer()
            && (loaded.music.tracks[app.track]
                .events
                .iter()
                .any(cat_smf_editor::score::note_view::note_on)
                || loaded.patches[app.track] != Patch::default())
    })
}

fn ensure(app: &mut App) -> Result<(), String> {
    let track = app.track;
    if app.loaded.as_ref().ok_or(message::no_song())?.patches[track].sequencer() {
        return Ok(());
    }
    if needs_track(app) {
        app.drum_editor.confirm_create = true;
        return Ok(());
    }
    let (patch, catalog) = prepare(app)?;
    crate::player::selection::store_track(app, track, &patch)?;
    app.drum_editor.catalog = Some(catalog);
    Ok(())
}

type Catalog = [Vec<PatchReference>; 4];
pub(crate) use catalog::prepare_in_background as prepare_catalog_in_background;
pub(crate) use pattern::input;
pub(crate) fn prepare(app: &mut App) -> Result<(Patch, Catalog), String> {
    let catalog = catalog::load(app)?;
    let settings = drums::Settings::default();
    let mut patch = Patch {
        layers: Vec::new(),
        drums: Some(settings.clone()),
        effects: Vec::new(),
        kit: None,
    };
    let explicit = app.player_selection.executable.clone();
    for (i, entries) in catalog.iter().enumerate() {
        let reference = catalog::default_of(i, entries);
        let instrument = app.state_cache.resolve(reference, |r| {
            crate::player::state_request::generate(r, explicit.clone())
        })?;
        patch.layers.push(ResolvedLayer {
            settings: cat_smf_editor::instrument_layers::Layer {
                id: settings.rows[i].layer,
                ..Default::default()
            },
            instrument: Some(instrument),
        });
    }
    Ok((patch, catalog))
}

impl State {
    pub(crate) fn command_target(&self) -> (usize, usize, u64) {
        (self.row, self.field, self.page)
    }
}

fn activate(app: &mut App) -> Result<(), String> {
    ensure(app)?;
    if app.drum_editor.confirm_create {
        return Ok(());
    }
    let state = &app.drum_editor;
    let row = state.row;
    let track = app.track;
    let patch = &app.loaded.as_ref().unwrap().patches[track];
    let settings = patch.drums.as_ref().ok_or(message::no_drum_settings())?;
    match state.field {
        0 => {
            let layer = settings.rows[row].layer;
            crate::player::selection::open_layer(app, layer);
        }
        1 => {
            app.drum_editor.input = Some(Input::Note {
                text: settings.rows[row].output.to_string(),
                focus: true,
            })
        }
        field if field >= playback::measure(app)?.steps.len() + 2 => {
            let extra = field - playback::measure(app)?.steps.len() - 2;
            match extra {
                0 => {
                    app.drum_editor.input = Some(Input::Velocity {
                        text: settings.rows[row].velocity.to_string(),
                        focus: true,
                    })
                }
                1 => {
                    app.drum_editor.input = Some(Input::Level {
                        text: values::level(patch, row)?.to_string(),
                        focus: true,
                    })
                }
                2 => return values::toggle_swing(app, row),
                3 if settings.rows[row].swing_enabled => {
                    app.drum_editor.input = Some(Input::Swing {
                        text: settings.rows[row].swing.to_string(),
                        focus: true,
                    })
                }
                _ => {}
            }
        }
        field => {
            let number = state.page + 1;
            app.edit_music(|m| drums::toggle_measure(m, track, row, number, field - 2))?;
        }
    }
    Ok(())
}

fn confirm(app: &mut App) -> Result<(), String> {
    let input = app.drum_editor.input.as_ref().ok_or(t("drum_no_input"))?;
    if let Input::Level { text, .. } = input {
        let db = text.parse::<f32>().map_err(|_| t("edit_invalid_db"))?;
        values::set_level(app, app.drum_editor.row, db)?;
        app.drum_editor.input = None;
        return Ok(());
    }
    let (field, text) = match input {
        Input::Note { text, .. } => (values::Field::Note, text),
        Input::Velocity { text, .. } => (values::Field::Velocity, text),
        Input::Swing { text, .. } => (values::Field::Swing, text),
        Input::Level { .. } => unreachable!(),
    };
    let value = text.parse::<u8>().map_err(|_| field.error())?;
    values::set(app, app.drum_editor.row, field, value)?;
    app.drum_editor.input = None;
    Ok(())
}

fn result(app: &mut App, result: Result<(), String>) {
    app.drum_editor.error = result.err();
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !is_open(app) || docked(app, ctx) {
        return;
    }
    draw(app, ctx, None);
}

/// Draws the grid as a pane; the window holding the pane already routed its keys.
pub(crate) fn pane(app: &mut App, ui: &mut egui::Ui) {
    if !docked(app, ui.ctx()) {
        return;
    }
    // Layout is loaded after session restoration. A placed grid presents the selected body
    // even when this container has never been opened in a floating sequencer.
    if !is_open(app)
        && !app.drum_editor.dismissed
        && crate::view::patterns::mode::editing(app, app.track).is_some()
    {
        display(app);
    }
    if !is_open(app) {
        return;
    }
    let ctx = ui.ctx().clone();
    draw(app, &ctx, Some(ui));
}

/// The grid lives in a pane, except inside a Views preview, which always shows it floating.
fn docked(app: &App, ctx: &egui::Context) -> bool {
    !super::command_input::preview_active(ctx)
        && super::dock::focus::placed(app, super::dock::ViewKind::StepSequencer)
}

/// One grid of the three, floating or in `pane`.
fn draw(app: &mut App, ctx: &egui::Context, pane: Option<&mut egui::Ui>) {
    if kit::active(app) {
        kit::show(app, ctx, pane);
        return;
    }
    if melody::active(app) {
        melody::show(app, ctx, pane);
        return;
    }
    if pane.is_none() {
        super::commands::route(app, ctx);
    }
    if !is_open(app) {
        return;
    }
    let mut action: Option<commands::Op> = None;
    widgets::show(app, ctx, pane, &mut action);
    if let Some(key) = action {
        commands::apply(app, key);
    }
}

/// A hidden dock window drops the grid's gesture and ends its preview note.
pub(crate) fn suspend(app: &mut App) {
    melody::suspend(app);
    if app.drum_editor.kit.take_preview() {
        app.audition.stop_key();
    }
}
