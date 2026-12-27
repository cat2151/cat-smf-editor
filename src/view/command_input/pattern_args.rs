//! Pattern-library operations own their arguments and searchable picker.
use super::*;
use crate::view::patterns::{self, Action};
use cat_smf_editor::i18n::t;
use cat_smf_editor::message;
use cat_smf_editor::score::pattern::{Catalog, operations};
fn midi_baseline(query: &str) -> Result<(u8, Option<u8>, u16), String> {
    let fields = query.split_whitespace().collect::<Vec<_>>();
    if fields.len() != 3 {
        return Err(t("command_enter_midi_baseline").into());
    }
    let channel = fields[0]
        .parse::<u8>()
        .ok()
        .filter(|c| (1..=16).contains(c))
        .ok_or(t("command_channel_range"))?
        - 1;
    let controller = if fields[1].eq_ignore_ascii_case("bend") {
        None
    } else {
        Some(
            fields[1]
                .parse::<u8>()
                .ok()
                .filter(|&cc| cat_smf_editor::score::pattern::automation::supported_cc(cc))
                .ok_or(t("command_unsupported_cc_baseline"))?,
        )
    };
    let value = fields[2]
        .parse::<u16>()
        .ok()
        .filter(|&v| v <= if controller.is_some() { 127 } else { 16383 })
        .ok_or(t("command_invalid_midi_baseline"))?;
    Ok((channel, controller, value))
}
pub(super) struct State {
    action: Action,
    pending_value: Option<String>,
    pending_container: Option<u64>,
    pattern: Option<u64>,
    sound: bool,
    structure: bool,
    midi: bool,
    song: u64,
    query: String,
    search: commands::SearchQuery,
    selected: usize,
    composing: bool,
    error: Option<String>,
}
impl State {
    pub(super) fn new(a: &App, action: Action) -> Result<Self, String> {
        Catalog::read(&a.loaded.as_ref().ok_or(message::no_smf_loaded())?.music)?;
        Ok(Self {
            action,
            pending_value: None,
            pending_container: None,
            pattern: None,
            sound: false,
            structure: false,
            midi: false,
            song: a.song_id,
            query: String::new(),
            search: Default::default(),
            selected: 0,
            composing: false,
            error: None,
        })
    }
    fn choices(&self, a: &App) -> Result<Vec<(Option<u64>, String)>, String> {
        let m = &a.loaded.as_ref().ok_or(message::no_smf_loaded())?.music;
        let c = Catalog::read(m)?;
        if self.sound {
            let out = c
                .tracks
                .iter()
                .filter(|(_, t)| c.sources.contains(t))
                .map(|(&id, &t)| {
                    (
                        Some(id),
                        cat_smf_editor::score::pattern::container_name(m, id, t),
                    )
                })
                .collect();
            Ok(out)
        } else {
            let mut p = c.patterns.values().collect::<Vec<_>>();
            p.sort_by_key(|p| (p.track, p.tick));
            Ok(p.into_iter()
                .map(|p| (Some(p.id), p.name.clone()))
                .collect())
        }
    }
    pub(super) fn preset(
        &mut self,
        value: Option<String>,
        container: Option<u64>,
    ) -> Result<(), String> {
        if value.is_some() && !matches!(self.action, Action::Structure | Action::MidiBaseline) {
            return Err(t("command_pattern_takes_no_value").into());
        }
        if container.is_some() && self.action != Action::MoveContainer {
            return Err(t("command_pattern_takes_no_container").into());
        }
        self.pending_value = value;
        self.pending_container = container;
        Ok(())
    }
    pub(super) fn apply(&mut self, a: &mut App, choice: Option<u64>) -> Result<bool, String> {
        if self.song != a.song_id {
            return Err(t("command_pattern_target_changed").into());
        }
        if self.midi {
            let id = self.pattern.ok_or(message::missing_pattern())?;
            let (channel, controller, value) = midi_baseline(&self.query)?;
            patterns::workspace::mutate(a, |m| {
                let c = Catalog::read(m)?;
                let owner = c
                    .patterns
                    .get(&id)
                    .ok_or(message::missing_pattern())?
                    .container;
                cat_smf_editor::score::pattern::automation::set_midi_baseline(
                    m, owner, channel, controller, value,
                )
            })?;
            return Ok(true);
        }
        if self.structure {
            let id = self.pattern.ok_or(message::missing_pattern())?;
            let division = a
                .loaded
                .as_ref()
                .ok_or(message::no_smf_loaded())?
                .music
                .division;
            let meters = cat_smf_editor::score::pattern::body::parse_meters(&self.query, division)?;
            patterns::workspace::mutate(a, |m| operations::resize(m, id, meters))?;
            return Ok(true);
        }
        if self.sound {
            patterns::membership::move_to(
                a,
                self.pattern.ok_or(message::missing_pattern())?,
                choice.ok_or(message::select_a_container())?,
            )?;
            a.patterns.selected = self.pattern;
            return Ok(true);
        }
        let id = choice.ok_or(t("command_select_pattern"))?;
        match self.action {
            Action::Create => return Err(t("command_invalid_create_input").into()),
            Action::Duplicate => patterns::library::create(a, Some(id))?,
            Action::Preview => {
                a.patterns.timing.pattern = None;
                patterns::preview::start(a, id)?;
                a.patterns.selected = Some(id);
            }
            Action::Structure => {
                let c = Catalog::read(&a.loaded.as_ref().ok_or(message::no_smf_loaded())?.music)?;
                self.query = c
                    .patterns
                    .get(&id)
                    .ok_or(message::missing_pattern())?
                    .meters
                    .iter()
                    .map(|m| format!("{}/{}", m.numerator, 1u64 << m.exponent))
                    .collect::<Vec<_>>()
                    .join(" ");
                self.pattern = Some(id);
                self.structure = true;
                if let Some(value) = self.pending_value.take() {
                    self.query = value;
                    return self.apply(a, None);
                }
                return Ok(false);
            }
            Action::MidiBaseline => {
                self.pattern = Some(id);
                self.midi = true;
                if let Some(value) = self.pending_value.take() {
                    self.query = value;
                    return self.apply(a, None);
                }
                self.query.clear();
                self.error = None;
                return Ok(false);
            }
            Action::MoveContainer => {
                self.pattern = Some(id);
                self.sound = true;
                if let Some(id) = self.pending_container.take() {
                    return self.apply(a, Some(id));
                }
                self.query.clear();
                self.selected = 0;
                self.error = None;
                return Ok(false);
            }
        }
        Ok(true)
    }
}
pub(super) fn show(a: &mut App, ctx: &egui::Context, s: &mut State, fresh: bool) -> bool {
    let events = ctx.input(|i| i.events.clone());
    let ime = s.composing || events.iter().any(|e| matches!(e, egui::Event::Ime(_)));
    let text = events.iter().any(|e| {
        matches!(
            e,
            egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Ime(_)
        )
    });
    s.search.update(&s.query);
    let all = match s.choices(a) {
        Ok(c) => c,
        Err(e) => {
            s.error = Some(e);
            vec![]
        }
    };
    let mut choices = all
        .iter()
        .filter(|(_, label)| s.search.matches_text(label))
        .collect::<Vec<_>>();
    let mut enter = false;
    let mut cancel = false;
    if fresh {
        for e in &events {
            if let egui::Event::Ime(e) = e {
                match e {
                    egui::ImeEvent::Preedit { text: t, .. } => s.composing = !t.is_empty(),
                    egui::ImeEvent::Commit(_) => s.composing = false,
                    _ => {}
                }
            }
            if !ime
                && let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = e
            {
                if let Some(m) = crate::view::list_navigation::movement(*key, *modifiers) {
                    s.selected = m.apply(s.selected, choices.len());
                }
                if commands::matches(*modifiers, Modifiers::NONE) && !repeat {
                    enter |= *key == Key::Enter && !text;
                    cancel |= *key == Key::Escape;
                }
            }
        }
    }
    if cancel {
        crate::play::transport::stop(a);
        return true;
    }
    if enter && (s.structure || s.midi) {
        match s.apply(a, s.pattern) {
            Ok(true) => return true,
            Err(e) => s.error = Some(e),
            _ => (),
        }
    }
    if enter
        && !(s.structure || s.midi)
        && let Some((id, _)) = choices.get(s.selected)
    {
        match s.apply(a, *id) {
            Ok(true) => return true,
            Ok(false) => {
                super::clear(ctx);
                ctx.request_repaint();
                return false;
            }
            Err(e) => s.error = Some(e),
        }
    }
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            ime || !matches!(
                e,
                egui::Event::Key {
                    key: Key::Enter
                        | Key::Escape
                        | Key::ArrowDown
                        | Key::ArrowUp
                        | Key::PageDown
                        | Key::PageUp,
                    ..
                }
            )
        })
    });
    if !fresh {
        super::clear(ctx);
    }
    let mut clicked = None;
    crate::view::presentation::modal(ctx, egui::Id::unique("pattern-argument")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.heading(s.action.label());
        ui.label(if s.midi {
            "Channel · CC / bend · value"
        } else if s.structure {
            "Measures (4/4 3/4)"
        } else if s.sound {
            "Container"
        } else {
            "Pattern"
        });
        let id = egui::Id::unique("pattern-argument-query");
        ctx.memory_mut(|m| m.request_focus(id));
        let r = ui.add(egui::TextEdit::singleline(&mut s.query).id(id));
        r.request_focus();
        if r.changed() {
            s.search.update(&s.query);
            s.selected = 0;
            s.error = None;
            choices = all
                .iter()
                .filter(|(_, label)| s.search.matches_text(label))
                .collect();
        }
        s.selected = s.selected.min(choices.len().saturating_sub(1));
        egui::ScrollArea::vertical()
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            )
            .max_height(360.0)
            .show(ui, |ui| {
                for (i, (id, label)) in choices
                    .iter()
                    .enumerate()
                    .filter(|_| !(s.structure || s.midi))
                {
                    if ui.selectable_label(i == s.selected, label).clicked() {
                        clicked = Some(*id);
                    }
                }
            });
        if let Some(e) = &s.error {
            ui.colored_label(egui::Color32::LIGHT_RED, e);
        }
    });
    if let Some(choice) = clicked {
        match s.apply(a, choice) {
            Ok(done) => return done,
            Err(e) => s.error = Some(e),
        }
    }
    false
}
#[cfg(test)]
mod tests;
