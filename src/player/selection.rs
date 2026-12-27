use crate::app::App;
use cat_smf_editor::message;
use cat_smf_editor::score::instrument::{self as chain_settings, Patch as Settings};
use std::path::{Path, PathBuf};

pub const DOWNLOAD: &str = "https://github.com/cat2151/cat-plugin-player/releases";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browser {
    Patch,
    Kit,
    Effect,
    MasterEffect,
}

#[derive(Default)]
pub struct State {
    pub kit_request: u64,
    pub kit_open: bool,
    pub kit_pattern: bool,
    pub setup: crate::player::setup::Setup,
    pub layer: Option<u64>,
    pub open: bool,
    pub error: Option<String>,
    pub executable: Option<PathBuf>,
    pub no_notes_error: bool,
    #[cfg(windows)]
    pub resident: Option<crate::player::resident_link::Link>,
    /// Starts the player; `None` runs the executable. Tests connect a client instead.
    #[cfg(windows)]
    pub launch: Option<crate::player::resident_link::Launch>,
}

pub fn resolve(
    explicit: Option<PathBuf>,
    executable: &Path,
    path: Option<std::ffi::OsString>,
) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return path
            .is_file()
            .then_some(path)
            .ok_or(cat_smf_editor::i18n::t("player_argument_not_executable").into());
    }
    if let Some(parent) = executable.parent() {
        let candidate = parent.join("cat-plugin-player.exe");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    if let Some(candidate) = sibling_release(executable)
        && candidate.is_file()
    {
        return Ok(candidate);
    }
    if let Some(path) = path {
        for directory in std::env::split_paths(&path) {
            let candidate = directory.join("cat-plugin-player.exe");
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err("cat-plugin-player is not installed. Build the sibling cat-plugin-player repo in release mode, place its executable beside the editor, add it to PATH, or pass --player <path>.".into())
}

fn sibling_release(executable: &Path) -> Option<PathBuf> {
    let profile = executable.parent()?;
    if !matches!(profile.file_name()?.to_str()?, "debug" | "release") {
        return None;
    }
    let target = profile.parent()?;
    if target.file_name()? != "target" {
        return None;
    }
    Some(
        target
            .parent()?
            .parent()?
            .join("cat-plugin-player/target/release/cat-plugin-player.exe"),
    )
}

#[cfg(test)]
pub fn open(app: &mut App, browser: Browser) {
    app.player_selection.layer = None;
    open_mode(app, browser, false, None);
}

pub fn open_layer(app: &mut App, id: u64) {
    if app
        .loaded
        .as_ref()
        .is_some_and(|l| l.patches[app.track].kit.is_some())
    {
        super::kit_selection::open(app, false, false);
        return;
    }
    app.player_selection.layer = Some(id);
    open_mode(app, Browser::Patch, false, None);
}

/// Opens the effect browser on chain position `slot`; the position after the
/// last effect adds one.
pub fn open_slot(app: &mut App, browser: Browser, slot: usize) {
    open_mode(app, browser, false, Some(slot));
}

pub(crate) fn open_mode(app: &mut App, browser: Browser, bulk: bool, slot: Option<usize>) {
    open_request(app, browser, bulk, slot, None);
}

pub(crate) fn open_random_role(app: &mut App, role: cmrt_patches::PatchRole) {
    app.player_selection.layer = None;
    open_request(app, Browser::Patch, false, None, Some(role));
}

fn open_request(
    app: &mut App,
    browser: Browser,
    bulk: bool,
    slot: Option<usize>,
    random_patch_role: Option<cmrt_patches::PatchRole>,
) {
    app.player_selection.no_notes_error = false;
    let Some(loaded) = &app.loaded else {
        return;
    };
    if browser == Browser::Patch
        && !bulk
        && loaded.patches[app.track].drums.is_none()
        && !crate::player::bulk::has_notes(&loaded.music.tracks[app.track])
        // A container sounds its patterns, even before the first one holds a note.
        && !cat_smf_editor::score::pattern::is_source(&loaded.music, app.track)
    {
        app.player_selection.open = true;
        app.player_selection.no_notes_error = true;
        app.player_selection.error =
            Some(cat_smf_editor::i18n::t("track_has_no_notes_conductor").into());
        return;
    }
    if browser == Browser::MasterEffect && loaded.music.format != 1 {
        app.player_selection.open = true;
        app.player_selection.error = Some(message::master_effects_require_smf_format_1().into());
        return;
    }
    let track = if bulk {
        crate::player::bulk::targets(&loaded.music)[0]
    } else {
        app.track
    };
    #[cfg(windows)]
    let result = crate::player::resident_link::request(
        app,
        crate::player::resident_link::Request {
            browser,
            track,
            slot,
            bulk,
            random_patch_role,
        },
    );
    #[cfg(not(windows))]
    let result: Result<(), String> = {
        let _ = (track, slot, random_patch_role);
        Err(cat_smf_editor::i18n::t("resident_player_requires_windows").into())
    };
    match result {
        Ok(()) => {
            app.player_selection.error = None;
            app.player_selection.open = false;
        }
        Err(error) => {
            app.player_selection.kit_open = false;
            app.player_selection.open = true;
            app.player_selection.error = Some(error);
        }
    }
}

/// Writes master effects into the loaded SMF, keeping the playback position.
pub fn store_master(
    app: &mut App,
    master: cat_smf_editor::master_effects::Settings,
) -> Result<(), String> {
    let loaded = app.loaded.as_ref().ok_or(message::no_smf_loaded())?;
    if *app.audition.master() == master {
        return Ok(());
    }
    let session = app.session();
    let before = loaded.music.clone();
    let mut music = before.clone();
    cat_smf_editor::master_references::write(
        &mut music,
        &cat_smf_editor::master_references::Effects {
            effects: master
                .effects
                .iter()
                .map(cat_smf_editor::score::layer_track::effect_reference)
                .collect::<Result<_, _>>()?,
        },
        &mut app
            .patch_roots
            .lookup(app.player_selection.executable.clone()),
    )?;
    app.saved.remember(&loaded.original, &music)?;
    let loaded = app.loaded.as_mut().unwrap();
    loaded.music = music;
    app.undo.push(before);
    loaded.refresh();
    app.audition.set_master(master);
    app.generation += 1;
    crate::view::patterns::refresh(app);
    if let Some(session) = session {
        app.restore_cursor(&session);
    }
    Ok(())
}

/// Writes one track's chain settings into the loaded SMF, keeping the playback position.
pub fn store_track(app: &mut App, track: usize, settings: &Settings) -> Result<(), String> {
    store_track_with(app, track, settings, |_| Ok(()))
}

pub(crate) fn store_track_with(
    app: &mut App,
    track: usize,
    settings: &Settings,
    edit: impl FnOnce(&mut cat_smf_editor::model::Music) -> Result<(), String>,
) -> Result<(), String> {
    let loaded = app.loaded.as_ref().ok_or(message::no_smf_loaded())?;
    let old = loaded
        .patches
        .get(track)
        .ok_or(cat_smf_editor::i18n::t("sound_owner_missing"))?
        .clone();
    if old == *settings {
        return Ok(());
    }
    let before = loaded.music.clone();
    let original = loaded.original.clone();
    let session = app.session();
    let mut music = before.clone();
    edit(&mut music)?;
    chain_settings::write(
        &mut music.tracks[track],
        settings,
        &mut app
            .patch_roots
            .lookup(app.player_selection.executable.clone()),
    )?;
    if let (Some(old), Some(new)) = (&old.drums, &settings.drums) {
        for (row, (&pitch, new)) in cat_smf_editor::score::drums::NOTES
            .iter()
            .zip(&new.rows)
            .enumerate()
        {
            if old.rows[row].velocity != new.velocity {
                for event in &mut music.tracks[track].events {
                    if cat_smf_editor::score::note_view::note_on(event) && event.data[0] == pitch {
                        event.data[1] = new.velocity;
                    }
                }
            }
        }
    }
    cat_smf_editor::score::macro_values::retain_unchanged_layers(
        &mut music.tracks[track],
        &old,
        settings,
    )?;
    follow_name(&mut music, track, &old, settings)?;
    cat_smf_editor::score::same_measure::validate(&music)?;
    crate::view::parameter_editor::pattern_targets::sound(app, &music, track, settings)?;
    app.saved.remember(&original, &music)?;
    let drums_live = old.sequencer()
        && settings.sequencer()
        && old.layers.len() == settings.layers.len()
        && old
            .layers
            .iter()
            .zip(&settings.layers)
            .all(|(before, after)| {
                let mut previous = before.settings.clone();
                previous.volume_db = after.settings.volume_db;
                previous.mute = after.settings.mute;
                previous == after.settings && before.instrument == after.instrument
            })
        && old.effects == settings.effects;
    let live = old.same_except_bypass(settings);
    let resume = if drums_live {
        None
    } else if live {
        app.audition.set_effect_bypass(track, settings);
        None
    } else {
        let resume = crate::play::selection_playback::suspend(app);
        app.audition.stop();
        resume
    };
    let loaded = app.loaded.as_mut().unwrap();
    loaded.music = music;
    loaded.patches[track] = settings.clone();
    loaded.refresh();
    app.undo.push(before);
    app.generation += 1;
    crate::view::patterns::refresh(app);
    if let Some(session) = session {
        app.restore_cursor(&session);
    }
    if drums_live {
        crate::play::transport::timeline::reload_drums(app, track);
    }
    if let Some(resume) = resume {
        crate::play::selection_playback::restore(app, resume);
    }
    Ok(())
}

/// A one-layer track still named after its sound, numbered or not as a new container is,
/// takes the name of its new sound; a name the user gave stays.
fn follow_name(
    music: &mut cat_smf_editor::model::Music,
    track: usize,
    old: &Settings,
    new: &Settings,
) -> Result<(), String> {
    let ([old], [new]) = (old.layers.as_slice(), new.layers.as_slice()) else {
        return Ok(());
    };
    let (old, new) = (old.name(), new.name());
    let Some(current) = music.tracks[track].name() else {
        return Ok(());
    };
    let named_after = current.strip_prefix(old.as_str()).is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix(' ')
                .is_some_and(|n| n.parse::<u32>().is_ok())
    });
    if old == new || !named_after {
        return Ok(());
    }
    let name = crate::view::patterns::library::numbered(music, &new, Some(track));
    cat_smf_editor::edit::tracks::rename(&mut music.tracks[track], &name)
}

#[path = "selection_ui.rs"]
mod ui;
pub use ui::show;
#[cfg(windows)]
pub(crate) use ui::show_loading;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod bulk_tests;

#[cfg(test)]
mod master_tests;
