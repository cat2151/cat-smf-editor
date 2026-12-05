//! Shared app operations. Enumeration is read-only; bindings and execution live together.
use crate::app::App;
use eframe::egui::{self, Key, Modifiers};

mod basic;
mod config_files;
mod execution;
pub(crate) use execution::{invoke, submit, Execution, Operation, Request};
pub(crate) mod descriptions;
mod menus;
mod mixer;
mod navigation;
mod ownership;
mod panes;
mod search;
pub(crate) use search::SearchQuery;
#[cfg(test)]
mod boundary;
#[cfg(test)]
mod keybind_tests;
#[cfg(test)]
mod tests;
pub(crate) use ownership::{owner, root_idle, root_owner, Screen};

type Execute = dyn Fn(&mut App, &egui::Context) -> bool;

pub struct Command {
    pub id: String,
    pub screen: Screen,
    pub name: String,
    pub keys: Vec<(Key, Modifiers)>,
    pub repeat: bool,
    description: String,
    search: String,
    screen_name: String,
    text_id: Option<&'static str>,
    target: Option<Target>,
    run: Box<Execute>,
}

impl Command {
    pub fn new(
        screen: Screen,
        id: impl Into<String>,
        keys: &[(Key, Modifiers)],
        run: impl Fn(&mut App, &egui::Context) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            screen,
            name: String::new(),
            keys: keys.into(),
            repeat: false,
            description: String::new(),
            search: String::new(),
            screen_name: String::new(),
            text_id: None,
            target: None,
            run: Box::new(move |a, c| {
                run(a, c);
                true
            }),
        }
    }
    pub fn plain(
        screen: Screen,
        id: impl Into<String>,
        keys: &[Key],
        run: impl Fn(&mut App, &egui::Context) + 'static,
    ) -> Self {
        Self::new(
            screen,
            id,
            &keys
                .iter()
                .map(|k| (*k, Modifiers::NONE))
                .collect::<Vec<_>>(),
            run,
        )
    }
    /// Only for names holding runtime data; every other name comes from the definitions.
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    pub fn repeating(mut self) -> Self {
        self.repeat = true;
        self
    }
    pub fn key_label(&self) -> String {
        self.keys
            .iter()
            .map(|(k, m)| {
                format!(
                    "{}{}{}{}",
                    if m.ctrl { "Ctrl+" } else { "" },
                    if m.alt { "Alt+" } else { "" },
                    if m.shift { "Shift+" } else { "" },
                    k.name()
                )
            })
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn label(&self) -> String {
        if self.screen == Screen::Global {
            return self.name.clone();
        }
        format!("{}: {}", self.screen_name, self.name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    song: u64,
    generation: u64,
    track: usize,
    event: Option<usize>,
    layer: (Option<u64>, usize),
    drums: (usize, usize, u64),
    effect: (Option<super::effects::Target>, usize),
    mixer: (bool, usize, bool),
    pane: usize,
    cursor: (
        Option<usize>,
        Option<u64>,
        Option<cat_smf_editor::score::musical_time::Position>,
    ),
    pattern: (Option<u64>, Option<u64>),
    measures: Option<(u64, u64)>,
    projection: (
        bool,
        Option<cat_smf_editor::score::pattern::editing::Context>,
        Option<cat_smf_editor::score::pattern::editing::Context>,
    ),
}
impl Target {
    pub(crate) fn of(a: &App) -> Self {
        Self {
            song: a.song_id,
            generation: a.generation,
            track: a.track,
            event: a.selected_event,
            layer: a.layer_editor.command_target(),
            drums: a.drum_editor.command_target(),
            effect: a.effect_editor.command_target(),
            mixer: (
                a.playback.mixer_focused(),
                a.playback.mixer_track,
                a.playback.mixer_master,
            ),
            pane: a.track_view.active,
            cursor: (
                a.cursor_row,
                a.track_view.cursor_tick,
                a.cursor_position.clone(),
            ),
            pattern: (a.patterns.selected, a.patterns.container),
            measures: super::event_selection::measures(a),
            projection: (
                a.note_mode,
                a.patterns.editing.clone(),
                a.patterns.raw_context.clone(),
            ),
        }
    }
}

/// Compare physical modifiers: Windows also sets command when Ctrl is held.
pub fn matches(actual: Modifiers, expected: Modifiers) -> bool {
    actual.ctrl == expected.ctrl
        && actual.alt == expected.alt
        && actual.shift == expected.shift
        && actual.mac_cmd == expected.mac_cmd
}

pub struct Spec<T> {
    pub id: &'static str,
    pub keys: Vec<(Key, Modifiers)>,
    pub action: T,
}
impl<T> Spec<T> {
    pub fn plain(id: &'static str, keys: &[Key], action: T) -> Self {
        Self {
            id,
            keys: keys.iter().map(|k| (*k, Modifiers::NONE)).collect(),
            action,
        }
    }
}

pub fn definitions(app: &App, screen: Screen) -> Vec<Command> {
    let mut result = Vec::new();
    if screen == Screen::EditStyle {
        super::edit_style::collect(&mut result);
        for c in &mut result {
            c.target = Some(Target::of(app));
        }
        return result;
    }
    super::patterns::mode::collect(app, screen, &mut result);
    basic::collect(app, screen, &mut result);
    config_files::collect(app, screen, &mut result);
    super::recording::collect(app, screen, &mut result);
    super::patterns::collect(app, screen, &mut result);
    menus::collect(app, screen, &mut result);
    navigation::collect(app, screen, &mut result);
    panes::collect(app, screen, &mut result);
    super::layers::commands::collect(app, screen, &mut result);
    super::drums::commands::collect(app, screen, &mut result);
    super::macro_editor::collect(app, screen, &mut result);
    super::parameter_editor::collect(app, screen, &mut result);
    super::effects::commands::collect(app, screen, &mut result);
    super::recent::commands::collect(app, screen, &mut result);
    super::event_selection::commands::collect(app, screen, &mut result);
    super::piano_roll::chord_timing::collect(app, screen, &mut result);
    super::mml_input::commands::collect(app, screen, &mut result);
    super::voicevox::collect(app, screen, &mut result);
    super::track_overview::collect(app, screen, &mut result);
    if app.patterns.confirming_creation() {
        result.retain(|c| {
            matches!(
                c.id.as_str(),
                "first-pattern.edit"
                    | "first-pattern.back"
                    | "first-pattern.container-prev"
                    | "first-pattern.container-next"
            )
        });
    }
    for c in &mut result {
        c.target = Some(Target::of(app));
    }
    result
}

/// A pane's filter field types text, yet its palette belongs to the pane.
fn palette_screen(app: &App, ctx: &egui::Context) -> Screen {
    if !app.patterns.workspace.input_open()
        && let Some(p) = super::patterns::workspace::focused_query(ctx)
    {
        p.screen()
    } else {
        owner(app, ctx)
    }
}

pub fn candidates(app: &App, ctx: &egui::Context) -> Vec<Command> {
    let current = palette_screen(app, ctx);
    let mut result = contextual_definitions(app, ctx, current);
    if !current.app_dialog() {
        result.extend(contextual_definitions(app, ctx, Screen::Global));
    }
    if !current.transient() {
        for screen in ownership::destinations(app) {
            if screen != current {
                // Opening a screen only to close it again does nothing.
                let close = screen.close();
                result.extend(
                    contextual_definitions(app, ctx, screen)
                        .into_iter()
                        .filter(|c| Some(c.id.as_str()) != close),
                );
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    result.retain(|c| seen.insert(c.id.clone()));
    result.retain(|c| c.id != "view.browse" || c.screen == current);
    result
}

pub fn execute(app: &mut App, ctx: &egui::Context, command: &Command) -> bool {
    if command.target.as_ref() != Some(&Target::of(app)) {
        return false;
    }
    // Rebuild from current domain conditions. Never use the saved closure after invalidation.
    let Some(fresh) = candidates(app, ctx)
        .into_iter()
        .find(|c| c.id == command.id && c.screen == command.screen)
    else {
        return false;
    };
    if !ownership::navigate(app, ctx, palette_screen(app, ctx), fresh.screen) {
        return false;
    }
    if let Some(valid) = definitions(app, fresh.screen)
        .into_iter()
        .find(|c| c.id == fresh.id)
    {
        (valid.run)(app, ctx)
    } else {
        false
    }
}

/// One owner per input batch, including its closing frame. No synthetic key events.
pub fn route(app: &mut App, ctx: &egui::Context) {
    if crate::view::modal::is_open(app) || super::modal::owns_frame(ctx) {
        return;
    }
    let token = super::modal::frame_token(ctx);
    let guard = egui::Id::unique(("command-route", ctx.viewport_id()));
    if ctx.data(|d| d.get_temp::<(egui::ViewportId, u64)>(guard)) == Some(token) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(guard, token));
    // Before dispatch: Esc for an open popup must not also cancel a selection under it.
    super::track_pane::close_warnings_on_escape(app, ctx);
    if super::presentation::popup_owns_input(ctx) {
        return;
    }
    let mut screen = owner(app, ctx);
    if screen == Screen::Lyrics {
        crate::view::voicevox::lyrics::keep_ime_enter(app, ctx);
    }
    if screen == Screen::ParameterPicker {
        super::parameter_editor::keep_ime(app, ctx);
    }
    if screen == Screen::Singer {
        crate::view::voicevox::singer::keep_ime(app, ctx);
    }
    if matches!(screen, Screen::Mml | Screen::Note) {
        super::text_input::keep_ime(ctx);
    }
    let events = ctx.input(|i| i.events.clone());
    for event in events {
        let mut defs = contextual_definitions(app, ctx, screen);
        // Global のキーはどの pane でも効き、入力欄・メニュー・dialog へは漏らさない。
        if matches!(screen, Screen::Main | Screen::Score) || pane_idle(app, screen) {
            defs.extend(contextual_definitions(app, ctx, Screen::Global));
        }
        let command = match event {
            egui::Event::Key {
                key,
                modifiers,
                pressed: true,
                repeat,
                ..
            } => defs.into_iter().find(|c| {
                (!repeat || c.repeat)
                    && c.keys
                        .iter()
                        .any(|(k, m)| *k == key && matches(modifiers, *m))
            }),
            _ => None,
        };
        if let Some(command) = command {
            (command.run)(app, ctx);
            ctx.request_repaint();
            ctx.input_mut(|i| i.events.retain(|e| e != &event));
            if super::modal::is_open(app) {
                super::comma_menu::swallow(ctx);
                break;
            }
            let next = owner(app, ctx);
            if next != screen {
                if matches!(
                    next,
                    Screen::Go | Screen::Tracks | Screen::Split | Screen::Play
                ) && matches!(
                    screen,
                    Screen::Main
                        | Screen::Go
                        | Screen::Tracks
                        | Screen::Timeline
                        | Screen::Overview
                ) {
                    screen = next;
                } else {
                    super::comma_menu::swallow(ctx);
                    break;
                }
            }
        }
    }
    // A keyboard pane reads its own keys after the window routes them.
    let keyboard = screen == Screen::Recording
        && super::dock::locate::view_at(app, ctx) == Some(super::dock::ViewKind::Keyboard);
    if screen.owns_keys() && !keyboard {
        super::comma_menu::swallow(ctx);
    }
}

#[cfg(test)]
pub(crate) fn run_direct(a: &mut App, c: &egui::Context, command: &Command) {
    (command.run)(a, c);
}

/// Runs the help command of the screen owning `ctx`; `false` when it has none.
pub(crate) fn help(app: &mut App, ctx: &egui::Context) -> bool {
    let Some(c) = definitions(app, owner(app, ctx))
        .into_iter()
        .find(|c| c.id == "app.help")
    else {
        return false;
    };
    (c.run)(app, ctx);
    true
}

/// Stop runs before transport advance; other commands run after it.
pub(crate) fn route_stop(app: &mut App, ctx: &egui::Context) {
    if crate::view::modal::is_open(app) || super::modal::owns_frame(ctx) {
        return;
    }
    let screen = owner(app, ctx);
    let Some(c) = definitions(app, screen)
        .into_iter()
        .find(|c| c.id == "app.stop")
    else {
        return;
    };
    let pressed=ctx.input(|i|i.events.iter().any(|e|matches!(e,egui::Event::Key{key:Key::Space,pressed:true,modifiers,..} if matches(*modifiers,Modifiers::SHIFT))));
    if pressed {
        (c.run)(app, ctx);
        ctx.input_mut(|i|i.events.retain(|e|!matches!(e,egui::Event::Key{key:Key::Space,modifiers,..} if matches(*modifiers,Modifiers::SHIFT))));
    }
}

/// The keys belong to a pane: neither window holds an input, a menu or a dialog.
fn pane_idle(app: &App, screen: Screen) -> bool {
    use crate::view::dock::focus;
    !screen.transient() && ownership::root_owner(app) == focus::screen(focus::focused(app))
}

fn contextual_definitions(app: &App, ctx: &egui::Context, screen: Screen) -> Vec<Command> {
    let mut definitions = definitions(app, screen);
    if ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
        definitions.retain(|c| c.id != "app.undo" && c.id != "edit.undo");
    }
    definitions
}

mod guide;
