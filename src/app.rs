mod creation;
mod edit_start;
mod lifecycle;
mod loading;
mod parameter_automation;
mod song_challenge;
pub(crate) mod sound;
mod startup;
pub(crate) mod undo;
use cat_smf_editor::message;
use cat_smf_editor::{model::Music, score::musical_time::MusicalTime, score::note_view::NoteView};
use eframe::egui;

pub struct App {
    pub lifecycle: lifecycle::State,
    pub edit_start: edit_start::State,
    pub startup: startup::State,
    pub selection_history: crate::view::selection_history::State,
    pub command_input: crate::view::command_input::State,
    pub external_editor: crate::store::external_editor::Editor,
    pub palette: crate::view::palette::State,
    pub song_challenge: crate::view::song_challenge::State,
    pub patterns: crate::view::patterns::State,
    pub undo: undo::History,
    pub file_open_requested: bool,
    pub recent: crate::view::recent::State,
    pub song_id: u64,
    pub track_rename: Option<crate::view::track_rename::Editing>,
    pub layer_editor: crate::view::layers::State,
    pub drum_editor: crate::view::drums::State,
    pub effect_editor: crate::view::effects::State,
    pub state_cache: cat_smf_editor::score::state_cache::Cache,
    pub patch_roots: crate::player::patch_roots::Cache,
    pub error_log: crate::store::error_log::Log,
    pub player_selection: crate::player::selection::State,
    pub saved: crate::store::saved::Document,
    pub settings_error: Option<String>,
    pub layout: crate::store::layout::Watch,
    /// The main window's pane holding the keyboard; `None` is the event list.
    pub pane_focus: Option<crate::view::dock::ViewKind>,
    pub pane_collapse: crate::view::dock::collapse::Collapsed,
    pub pane_tiles: crate::view::dock::tiles::Trees,
    pub layout_picker: crate::view::dock::picker::Picker,
    pub config: crate::store::config::Store,
    pub comma_menu: crate::view::comma_menu::State,
    pub voicevox: crate::view::voicevox::State,
    pub analysis: crate::view::analysis::State,
    pub event_selection: crate::view::event_selection::State,
    pub mml_input: crate::view::mml_input::State,
    pub busy: crate::view::busy::State,
    pub edit_style: Option<crate::view::edit_style::Style>,
    pub opening: crate::view::opening::State,
    pub note_edit: Option<crate::view::note_edit::Editing>,
    pub trill_edit: Option<crate::view::trill_edit::Editing>,
    /// Set by `e` / `.`; the row drawing the cursor's note opens this field.
    pub note_edit_request: Option<crate::view::note_edit::Field>,
    pub edit_menu: crate::view::edit_menu::State,
    pub piano_roll: crate::view::piano_roll::State,
    pub track_overview: crate::view::track_overview::State,
    pub staff: crate::view::staff::State,
    pub tempo_curve: crate::view::tempo_curve::State,
    pub macro_editor: crate::view::macro_editor::State,
    pub parameter_editor: crate::view::parameter_editor::State,
    pub last_command: Option<crate::view::edit_menu::Command>,
    pub loaded: Option<Loaded>,
    pub load_error: Option<String>,
    pub invalid_smf_name: Option<String>,
    /// The previous session's file no longer exists at startup.
    pub missing_last_mid: Option<std::path::PathBuf>,
    pub track: usize,
    pub track_view: crate::cursor::split::State,
    pub selected_event: Option<usize>,
    pub reset_scroll: bool,
    pub generation: u64,
    pub note_mode: bool,
    /// Note rows draw a dark keyboard behind their cells instead of beside them.
    pub help_open: bool,
    pub help: crate::view::help::State,
    pub cursor_row: Option<usize>,
    pub cursor_position: Option<cat_smf_editor::score::musical_time::Position>,
    pub reveal_cursor: bool,
    pub audition: crate::play::audition::Audition,
    pub mascot: crate::play::mascot::State,
    pub playback: crate::play::playback::Playback,
}
pub(crate) type Arrangement = (
    cat_smf_editor::score::pattern::Catalog,
    cat_smf_editor::score::scene::Collection,
);

pub(crate) fn read_arrangement(music: &Music) -> Option<Arrangement> {
    Some((
        cat_smf_editor::score::pattern::Catalog::read(music).ok()?,
        cat_smf_editor::score::scene::read(music).ok()?,
    ))
}

pub struct Loaded {
    pub display_music: Option<Music>,
    pub patches: Vec<cat_smf_editor::score::instrument::Patch>,
    pub original: std::path::PathBuf,
    pub name: String,
    pub music: Music,
    pub time: MusicalTime,
    pub keys: cat_smf_editor::score::key_signature::KeySignatures,
    pub track_titles: Vec<String>,
    pub note_views: Vec<NoteView>,
    /// `music`'s tracks as they sound, rebuilt with `music`.
    pub expansions: Vec<crate::play::playback::Expansion>,
    /// `music`'s patterns and arrangement, rebuilt with `music`; `None` while they do not parse.
    pub arrangement: Option<Arrangement>,
    pub time_columns: Vec<crate::view::time_columns::TimeColumns>,
    pub display_rows: Vec<cat_smf_editor::score::display_rows::DisplayRows>,
}
impl Loaded {
    pub(crate) fn edit_range(
        &self,
        context: &cat_smf_editor::score::pattern::editing::Context,
    ) -> Result<(u64, u64), String> {
        let (catalog, collection) = self
            .arrangement
            .as_ref()
            .ok_or(cat_smf_editor::message::pattern_edit_target_no_longer_exists())?;
        context.edit_range_in(catalog, collection)
    }
}
impl App {
    pub(crate) fn empty() -> Self {
        Self {
            lifecycle: Default::default(),
            edit_start: Default::default(),
            startup: Default::default(),
            command_input: Default::default(),
            external_editor: Default::default(),
            palette: Default::default(),
            song_challenge: Default::default(),
            patterns: Default::default(),
            selection_history: Default::default(),
            undo: Default::default(),
            file_open_requested: false,
            recent: Default::default(),
            song_id: 0,
            track_rename: None,
            layer_editor: Default::default(),
            drum_editor: Default::default(),
            effect_editor: Default::default(),
            state_cache: cat_smf_editor::score::state_cache::Cache::new(
                crate::store::config::directory(),
            ),
            patch_roots: crate::player::patch_roots::Cache::new(crate::store::config::directory()),
            error_log: crate::store::error_log::Log::default(),
            player_selection: crate::player::selection::State::default(),
            saved: crate::store::saved::Document::new(crate::store::config::directory()),
            settings_error: None,
            layout: Default::default(),
            pane_focus: None,
            pane_collapse: Default::default(),
            pane_tiles: Default::default(),
            layout_picker: Default::default(),
            config: Default::default(),
            comma_menu: crate::view::comma_menu::State::default(),
            voicevox: Default::default(),
            analysis: crate::view::analysis::State::default(),
            event_selection: Default::default(),
            mml_input: Default::default(),
            busy: Default::default(),
            edit_style: None,
            opening: Default::default(),
            note_edit: None,
            trill_edit: None,
            note_edit_request: None,
            edit_menu: crate::view::edit_menu::State::default(),
            piano_roll: crate::view::piano_roll::State::default(),
            track_overview: Default::default(),
            staff: crate::view::staff::State::default(),
            tempo_curve: crate::view::tempo_curve::State::default(),
            macro_editor: Default::default(),
            parameter_editor: Default::default(),
            last_command: None,
            loaded: None,
            load_error: None,
            invalid_smf_name: None,
            missing_last_mid: None,
            track: 0,
            track_view: crate::cursor::split::State::default(),
            selected_event: None,
            reset_scroll: true,
            generation: 0,
            note_mode: true,
            help_open: false,
            help: Default::default(),
            cursor_row: None,
            cursor_position: None,
            reveal_cursor: false,
            audition: crate::play::audition::Audition::default(),
            playback: crate::play::playback::Playback::default(),
            mascot: Default::default(),
        }
    }
    /// Applies an edit in memory and keeps the cursor position.
    pub fn edit_music(
        &mut self,
        edit: impl FnOnce(&mut Music) -> Result<(), String>,
    ) -> Result<(), String> {
        let loaded = self.loaded.as_ref().ok_or(message::no_smf_loaded())?;
        let before = loaded.music.clone();
        if !self.can_edit_notes(self.track) {
            return Err(message::edit_pattern_from_destination_track().into());
        }
        let view = loaded.visible().clone();
        let mut music = view.clone();
        edit(&mut music)?;
        if let Some(context) = crate::view::patterns::mode::editing(self, self.track) {
            music = context.map(&before, &view, &music)?;
        }
        cat_smf_editor::edit::regenerate(&mut music)?;
        if !self.note_mode {
            cat_smf_editor::score::same_measure::validate(&music)?;
        }
        if cat_smf_editor::smf_io::encode(&before)? == cat_smf_editor::smf_io::encode(&music)? {
            return Ok(());
        }
        self.apply_music(music)?;
        self.undo.push(before);
        Ok(())
    }
    pub fn can_edit_notes(&self, track: usize) -> bool {
        !self.loaded.as_ref().is_some_and(|loaded| {
            cat_smf_editor::score::chord_guide::supported(&loaded.music)
                && loaded
                    .music
                    .tracks
                    .get(track)
                    .is_some_and(cat_smf_editor::score::chord_guide::is_guide)
        }) && crate::view::patterns::mode::can_edit_notes(self, track)
    }
    pub fn select_track(&mut self, track: usize) {
        self.set_track(track);
        crate::view::patterns::track_selected(self);
    }

    /// Rebind the current track without performing a user navigation.
    pub(crate) fn set_track(&mut self, track: usize) {
        if self.track != track {
            self.note_edit = None;
            self.note_edit_request = None;
            self.patterns.raw_context = None;
            self.patterns.editing = None;
            crate::view::patterns::refresh(self);
            crate::view::macro_editor::cancel(self);
            self.layer_editor.open = false;
            crate::view::drums::close(self);
            self.parameter_editor.close();
            self.effect_editor.close_track();
        }
        self.player_selection.no_notes_error = false;
        if self.player_selection.open {
            self.player_selection.open = false;
        }
        if let Some(tracks) = &mut self.track_view.split {
            tracks[self.track_view.active] = track;
        }
        self.track_view.cursor_tick = None;
        self.track = track;
        self.selected_event = None;
        self.cursor_row = None;
        self.cursor_position = None;
        self.reveal_cursor = false;
        self.playback.open = false;
        self.reset_scroll = true;
    }
}

impl App {
    pub(crate) fn apply_note_music(&mut self, music: Music, view: &Music) -> Result<(), String> {
        let loaded = self.loaded.as_ref().ok_or(message::no_smf_loaded())?;
        if !self.can_edit_notes(self.track) {
            return Err(message::edit_pattern_from_destination_track().into());
        }
        let mut music =
            if let Some(context) = crate::view::patterns::mode::editing(self, self.track) {
                context.map(&loaded.music, view, &music)?
            } else {
                music
            };
        if self.patterns.editing.is_some() {
            cat_smf_editor::edit::regenerate(&mut music)?;
        }
        if !self.note_mode {
            cat_smf_editor::score::same_measure::validate(&music)?;
        }
        self.apply_music(music)
    }
}
impl Loaded {
    pub fn visible(&self) -> &Music {
        self.display_music.as_ref().unwrap_or(&self.music)
    }
    pub fn refresh(&mut self) {
        self.display_music = None;
        self.time = MusicalTime::new(&self.music);
        self.keys = cat_smf_editor::score::key_signature::KeySignatures::new(&self.music);
        self.note_views = self
            .music
            .tracks
            .iter()
            .map(|t| NoteView::new(&t.events))
            .collect();
        self.expansions = crate::play::playback::expand_all(&self.music, &self.note_views);
        self.arrangement = read_arrangement(&self.music);
        self.refresh_display();
    }
    pub(crate) fn refresh_display(&mut self) {
        self.track_titles = self
            .music
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| format!("{} · {}", i + 1, t.name().unwrap_or_else(|| "—".into())))
            .collect();
        self.display_rows = self
            .visible()
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                cat_smf_editor::score::display_rows::DisplayRows::new(
                    &t.events,
                    &self.note_views[i].rows,
                    self.time.map(i),
                )
            })
            .collect();
        self.time_columns = self
            .visible()
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| crate::view::time_columns::TimeColumns::new(&t.events, self.time.map(i)))
            .collect();
    }
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        self.lifecycle.observe_input(ctx);
        crate::frame_trace::begin(frame);
        cat_smf_editor::startup_trace::publish();
        if cat_smf_editor::startup_trace::quit_requested() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        #[cfg(windows)]
        let started = std::time::Instant::now();
        crate::view::analysis::owner::remember(frame);
        self.log_errors();
        if !crate::view::opening::pending(self) {
            let _span = crate::frame_trace::span("prefetch");
            crate::view::recent::prefetch(self, ctx);
        }
        crate::view::show(self, ui);
        if !self.player_selection.setup.is_active()
            && !self.patterns.workspace.input_open()
            && !self.song_challenge.modal_open()
        {
            crate::view::files::open_dialog(self, ctx, frame);
            crate::view::voicevox::pick_dialog(self, ctx, frame);
        }
        {
            let _span = crate::frame_trace::span("save_session");
            self.save_session();
        }
        self.close(ctx);
        crate::view::busy::show(self, ctx);
        self.log_errors();
        #[cfg(windows)]
        crate::player::resident_link::trace_frame(self, started);
        crate::frame_trace::end(ctx, || {
            let track = self.playback.active.as_ref()?.clock_track;
            crate::play::transport::tick_for(self, track)
        });
    }

    /// editor が起動した外部プロセスを落とす。
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.lifecycle.stop_native_cache_cleanup();
        // A preview of the list of layouts was never kept.
        crate::view::dock::picker::cancel(self);
        crate::store::layout::archive_in_use(self);
        self.config.persist();
        crate::play::mascot::shut_down(self);
        crate::play::sung::prerender::shut_down(self);
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if !self.player_selection.setup.is_active() && !self.patterns.workspace.input_open() {
            drop_tab(raw_input);
        }
    }
}

/// Removes Tab so egui never moves keyboard focus onto a widget, which would mute the view's shortcuts.
pub(crate) fn drop_tab(raw_input: &mut egui::RawInput) {
    raw_input.events.retain(|e| {
        !matches!(
            e,
            egui::Event::Key {
                key: egui::Key::Tab,
                ..
            }
        )
    });
}

#[cfg(test)]
mod tests;
