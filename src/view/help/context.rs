use crate::app::App;
use crate::view::commands::{Screen, owner};
use crate::view::dock::{ViewKind, locate::view_at};
use eframe::egui;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Target {
    #[default]
    Main,
    Piano,
    Tempo,
    Parameter,
    Overview,
    Layers,
    Effects,
    Drums,
    Macro,
    Picker,
    Scene,
    Song,
    Views,
    Mml,
    Palette,
    Recording,
    Mixer,
    Singer,
    Recent,
    Selection,
    SelectionMenu,
    LayoutHistory,
}

#[derive(Default)]
pub struct State {
    pub(super) target: Target,
    pub(super) geometry: Option<[f32; 4]>,
    /// Built when the window opens and kept while it lives: a changed builder
    /// moves the native window, which would fight the user's drag.
    pub(super) builder: Option<egui::ViewportBuilder>,
    /// Lifts the help window above the others at its next frame.
    pub(crate) raise: bool,
    /// When the frame started blinking, so that the summoned help is noticed.
    pub(super) flash: Option<std::time::Instant>,
}

/// Called before modal suspension, including native companion viewports.
pub(crate) fn input(a: &mut App, ctx: &egui::Context) {
    if a.song_challenge.modal_open() || view_at(a, ctx) == Some(ViewKind::Help) {
        return;
    }
    // In the palette F1 belongs to the selected command's explanation.
    if a.palette.owns_viewport(ctx) {
        return;
    }
    // `?` is text while a text field has the focus.
    let typing = ctx
        .memory(|m| m.focused())
        .is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
    let (f1, question) = ctx.input(|i| {
        let repeat = i
            .events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { repeat: true, .. }));
        (
            i.events.iter().any(|e| {
                matches!(e,
            egui::Event::Key { key: egui::Key::F1, pressed: true, repeat: false, modifiers, .. }
            if *modifiers == egui::Modifiers::NONE)
            }),
            !typing
                && !repeat
                && i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Text(t) if t == "?")),
        )
    });
    if f1 || question {
        // A screen's own help command also resets what it was typing, such as a count.
        if owner(a, ctx) == Screen::Help || !crate::view::commands::help(a, ctx) {
            super::summon(a);
        }
        ctx.input_mut(|i| {
            i.events.retain(|e| match e {
                egui::Event::Key {
                    key: egui::Key::F1, ..
                } => false,
                egui::Event::Text(t) => !(question && t == "?"),
                _ => true,
            })
        });
        ctx.request_repaint();
    }
}

pub(crate) fn observe(a: &mut App, ctx: &egui::Context) {
    if view_at(a, ctx) == Some(ViewKind::Help) {
        return;
    }
    let next = resolve(a, ctx);
    // A disposed editor must not survive merely because Help has focus.
    if ctx.input(|i| i.viewport().focused.unwrap_or(i.focused)) || !valid(a, a.help.target) {
        a.help.target = next;
    }
}

/// Called in the keyboard windows, which hold the session while they run.
pub(crate) fn observe_recording(a: &mut App, ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().focused.unwrap_or(i.focused)) {
        a.help.target = Target::Recording;
    }
}

fn resolve(a: &App, ctx: &egui::Context) -> Target {
    if view_at(a, ctx) == Some(ViewKind::Keyboard) {
        return Target::Recording;
    }
    if a.palette.is_open() {
        return Target::Palette;
    }
    if a.command_input.views_open() {
        return Target::Views;
    }
    match owner(a, ctx) {
        Screen::Mml => Target::Mml,
        Screen::Mixer => Target::Mixer,
        Screen::Singer => Target::Singer,
        Screen::Recent => Target::Recent,
        Screen::Selection => Target::Selection,
        Screen::SelectionMenu => Target::SelectionMenu,
        Screen::LayoutPicker => Target::LayoutHistory,
        Screen::Scene => Target::Scene,
        Screen::Song => Target::Song,
        // A query belongs to its pane, not to an unrelated root editor.
        Screen::ArrangementInput => {
            crate::view::patterns::workspace::pane(a, ctx).map_or(Target::Main, |p| match p {
                crate::view::patterns::workspace::Pane::Scene => Target::Scene,
                crate::view::patterns::workspace::Pane::Song => Target::Song,
            })
        }
        Screen::Analysis => Target::Main,
        _ => resolve_root(a, ctx),
    }
}

fn resolve_root(a: &App, ctx: &egui::Context) -> Target {
    match owner(a, ctx) {
        Screen::Layers | Screen::LayerInput => Target::Layers,
        Screen::Effects => Target::Effects,
        Screen::Drums | Screen::DrumInput | Screen::DrumCreate => Target::Drums,
        Screen::MacroEditor => Target::Macro,
        Screen::ParameterPicker => Target::Picker,
        Screen::Overview => Target::Overview,
        Screen::Timeline | Screen::ParameterInput => timeline(a, ctx),
        Screen::ChordTiming => Target::Piano,
        _ => Target::Main,
    }
}

fn timeline(a: &App, ctx: &egui::Context) -> Target {
    // Egui's frontmost window is the keyboard recipient within the root viewport.
    let top = ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle));
    for (target, ids) in [
        (Target::Piano, ["Piano roll", "piano-roll-maximized"]),
        (Target::Tempo, ["Tempo curve", "tempo-curve-maximized"]),
        (
            Target::Parameter,
            ["parameter-curve", "parameter-curve-maximized"],
        ),
    ] {
        if valid(a, target)
            && top.is_some_and(|l| ids.iter().any(|id| l.id == egui::Id::unique(id)))
        {
            return target;
        }
    }
    if a.parameter_editor.open {
        Target::Parameter
    } else if a.piano_roll.open {
        Target::Piano
    } else if a.tempo_curve.open {
        Target::Tempo
    } else {
        Target::Main
    }
}

fn valid(a: &App, target: Target) -> bool {
    match target {
        Target::Main => true,
        Target::Piano => a.piano_roll.open,
        Target::Tempo => a.tempo_curve.open,
        Target::Parameter => a.parameter_editor.open,
        Target::Overview => a.track_overview.open,
        Target::Layers => a.layer_editor.open,
        Target::Effects => a.effect_editor.is_open(),
        Target::Drums => crate::view::drums::is_open(a),
        Target::Macro => a.macro_editor.open(),
        Target::Picker => a.parameter_editor.picker_open(),
        Target::Scene => {
            crate::view::patterns::mode::song_window(a) && a.patterns.workspace.scene_window
        }
        Target::Song => crate::view::patterns::mode::song_window(a),
        Target::Views => a.command_input.views_open(),
        Target::Mml => a.mml_input.open,
        Target::Palette => a.palette.is_open(),
        Target::Recording => a.patterns.recording.is_open(),
        Target::Mixer => a.playback.mixer_focused(),
        Target::Singer => a.voicevox.singer.is_some(),
        Target::Recent => a.recent.open,
        Target::Selection => {
            crate::view::event_selection::valid(a)
                && a.event_selection.command_screen() == Screen::Selection
        }
        Target::SelectionMenu => {
            crate::view::event_selection::valid(a)
                && a.event_selection.command_screen() == Screen::SelectionMenu
        }
        Target::LayoutHistory => a.layout_picker.active(),
    }
}
