//! A modal over a suspended input owner. Transport and workers keep updating.
use super::commands::{self, Command};
use crate::app::App;
use eframe::egui::{self, Key, Modifiers};
mod history;
mod tooltip;
use super::command_row as row;
use super::modal::Origin;
use super::modal::{clear, frame_token};
#[cfg(test)]
pub(crate) mod tests;

#[derive(Default)]
pub struct State {
    history: history::History,
    descriptions: commands::descriptions::Catalog,
    origin: Option<Origin>,
    query: String,
    search: commands::SearchQuery,
    selected: usize,
    commands: Vec<Command>,
    reveal: bool,
    composing: bool,
    description_open: bool,
    geometry: Option<(f32, f32)>,
    handled: Option<(egui::ViewportId, u64)>,
}
impl State {
    pub(crate) fn owns_viewport(&self, ctx: &egui::Context) -> bool {
        self.origin
            .as_ref()
            .is_some_and(|o| o.viewport == ctx.viewport_id())
    }
    pub fn is_open(&self) -> bool {
        self.origin.is_some()
    }
    #[cfg(test)]
    pub(crate) fn origin(&self) -> Option<(egui::ViewportId, commands::Screen)> {
        self.origin.as_ref().map(|o| (o.viewport, o.screen()))
    }
    pub(crate) fn viewport(&self) -> Option<egui::ViewportId> {
        self.origin.as_ref().map(|o| o.viewport)
    }
    pub(crate) fn owns_root(&self) -> bool {
        self.origin
            .as_ref()
            .is_some_and(|o| o.viewport == egui::ViewportId::ROOT)
    }
}

/// Save the real input, then give background widgets an inert input state.
pub(crate) fn begin(a: &mut App, ctx: &egui::Context) -> Option<egui::InputState> {
    let token = frame_token(ctx);
    let opening=ctx.input(|i|i.events.iter().any(|e|matches!(e,egui::Event::Key{key:Key::P,pressed:true,repeat:false,modifiers,..} if commands::matches(*modifiers,Modifiers::CTRL|Modifiers::SHIFT))));
    if !a.palette.is_open() && opening && a.palette.handled != Some(token) {
        let origin = Origin::capture(a, ctx);
        let directory = a.config.path.as_ref().and_then(|path| path.parent());
        if let Err(error) = a.external_editor.load_once(directory) {
            a.load_error = Some(error);
        }
        let mut descriptions = std::mem::take(&mut a.palette.descriptions);
        descriptions.reload(&mut a.load_error);
        let commands = descriptions.apply(commands::candidates(a, ctx));
        a.palette = State {
            history: history::History::load(a),
            origin: Some(origin),
            commands,
            descriptions,
            reveal: true,
            ..Default::default()
        };
        a.palette.handled = Some(token);
        clear(ctx);
    }
    if !a.palette.is_open() {
        if a.palette.handled == Some(token) {
            clear(ctx);
        }
        return None;
    }
    Some(super::modal::suspend(
        ctx,
        a.palette.origin.as_ref().unwrap(),
    ))
}

pub(crate) fn end(a: &mut App, ctx: &egui::Context, input: Option<egui::InputState>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("modal-suspended"), false));
    let Some(input) = input else {
        return;
    };
    let mut palette = std::mem::take(&mut a.palette);
    let Some(origin) = &palette.origin else {
        a.palette = palette;
        return;
    };
    if origin.viewport != ctx.viewport_id() {
        a.palette = palette;
        clear(ctx);
        return;
    }
    let invalid = !origin.current(a, ctx);
    if !invalid {
        origin.restore_cursor(a);
    }
    super::modal::resume(ctx, input);
    let token = frame_token(ctx);
    let fresh = palette.handled != Some(token);
    palette.handled = Some(token);
    let mut execute = false;
    let mut cancel = false;
    if invalid {
        palette.commands = palette.descriptions.apply(commands::candidates(a, ctx));
        palette.origin = Some(Origin::capture_with_focus(a, ctx, origin));
        palette.selected = 0;
        palette.description_open = false;
        palette.reveal = true;
    }
    let events = ctx.input(|i| i.events.clone());
    let ime_enter = palette.composing || events.iter().any(|e| matches!(e, egui::Event::Ime(_)));
    let mut filtered = filter(
        &palette.commands,
        &palette.query,
        &mut palette.search,
        &palette.history,
    );
    if fresh {
        for event in &events {
            if let egui::Event::Ime(ime) = event {
                match ime {
                    egui::ImeEvent::Preedit { text, .. } => palette.composing = !text.is_empty(),
                    egui::ImeEvent::Commit(_) => {
                        palette.composing = false
                    }
                    _ => {}
                }
            }
        }
        for event in &events {
            if let egui::Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            {
                if !ime_enter
                    && let Some(action) = super::list_navigation::movement(*key, *modifiers)
                {
                    palette.selected = action.apply(palette.selected, filtered.len());
                    palette.description_open = false;
                    palette.reveal = true;
                    continue;
                }
                if !commands::matches(*modifiers, Modifiers::NONE) {
                    continue;
                }
                match key {
                    Key::F1 if !*repeat && !ime_enter => {
                        palette.description_open = !palette.description_open
                            && filtered
                                .get(palette.selected)
                                .is_some_and(|&i| !palette.commands[i].description().is_empty());
                        palette.reveal = true;
                    }
                    Key::Escape if !ime_enter && palette.description_open => {
                        palette.description_open = false;
                    }
                    Key::Escape if !ime_enter => cancel = true,
                    Key::Enter if !*repeat && !ime_enter && !invalid => execute = true,
                    _ => {}
                }
            }
        }
    }
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            !matches!(e, egui::Event::Key { key: Key::P, .. })
                && !(matches!(
                    e,
                    egui::Event::Key {
                        key: Key::Enter | Key::Escape | Key::F1,
                        ..
                    }
                ) && !ime_enter)
                && !(matches!(e, egui::Event::Key { key, modifiers, .. }
                    if super::list_navigation::movement(*key, *modifiers).is_some())
                    && !ime_enter)
        })
    });
    if !fresh {
        clear(ctx);
    }
    palette.selected = palette.selected.min(filtered.len().saturating_sub(1));
    let search_input = events.iter().any(|e| {
        matches!(
            e,
            egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Ime(_)
        )
    });
    let chosen = (execute && !search_input)
        .then(|| filtered.get(palette.selected).copied())
        .flatten();
    if cancel || chosen.is_some() {
        clear(ctx);
        if let Some(origin) = &palette.origin {
            origin.restore_focus(ctx);
        }
        let completed = cancel
            || chosen.is_some_and(|index| commands::execute(a, ctx, &palette.commands[index]));
        if completed {
            if !cancel && let Some(index) = chosen {
                palette
                    .history
                    .record(&palette.query, &palette.commands[index]);
                if let Err(error) = palette.history.save(a) {
                    a.config.error = Some(error);
                }
            }
            palette.origin = None;
            palette.commands.clear();
            a.palette = palette;
            ctx.request_repaint();
            return;
        }
        palette.commands = palette.descriptions.apply(commands::candidates(a, ctx));
        palette.selected = 0;
        palette.reveal = true;
        filtered = filter(
            &palette.commands,
            &palette.query,
            &mut palette.search,
            &palette.history,
        );
    }
    let id = egui::Id::unique("command-palette");
    let (width, left) = *palette.geometry.get_or_insert_with(|| {
        let style = ctx.global_style();
        let text_width = palette
            .commands
            .iter()
            .map(|command| row::width(ctx, command))
            .fold(0.0, f32::max);
        let margins = egui::Frame::popup(&style).total_margin().sum().x;
        let width = (text_width
            + 2.0 * style.spacing.button_padding.x
            + style.spacing.scroll.allocated_width())
        .ceil()
        .min((ctx.content_rect().width() - 40.0 - margins).max(1.0));
        (
            width,
            ctx.content_rect().center().x - (width + margins) / 2.0,
        )
    });
    let area = egui::Modal::default_area(id).anchor(
        egui::Align2::LEFT_TOP,
        egui::vec2(left - ctx.content_rect().left(), 8.0),
    );
    crate::view::presentation::modal(ctx, id)
        .area(area)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Keep room to grow again after clearing a filter, without reserving it.
            ui.set_max_height((ctx.content_rect().bottom() - ui.min_rect().top() - 24.0).max(1.0));
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique("command-palette-query")));
            let response = ui.add(
                egui::TextEdit::singleline(&mut palette.query)
                    .id(egui::Id::unique("command-palette-query"))
                    .desired_width(f32::INFINITY),
            );
            response.request_focus();
            if response.changed() {
                palette.selected = 0;
                palette.description_open = false;
                palette.reveal = true;
                filtered = filter(
                    &palette.commands,
                    &palette.query,
                    &mut palette.search,
                    &palette.history,
                );
            }
            super::list_navigation::position(ui, palette.selected, filtered.len());
            egui::ScrollArea::vertical()
                .id_salt("palette-results")
                .max_height((ctx.content_rect().bottom() - ui.cursor().top() - 24.0).max(1.0))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (row, &index) in filtered.iter().enumerate() {
                        let command = &palette.commands[index];
                        let response = row::show(ui, command, row == palette.selected);
                        if row == palette.selected && palette.reveal {
                            response.scroll_to_me(Some(egui::Align::Center));
                        }
                        if response.clicked() {
                            palette.description_open = false;
                            palette.selected = row;
                        }
                        tooltip::show(
                            &response,
                            command,
                            palette.description_open && row == palette.selected,
                            !palette.description_open,
                        );
                    }
                });
        });
    palette.reveal = false;
    a.palette = palette;
    clear(ctx);
}

fn filter(
    commands: &[Command],
    query: &str,
    search: &mut commands::SearchQuery,
    history: &history::History,
) -> Vec<usize> {
    search.update(query);
    let mut result: Vec<_> = commands
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.matches_query(search).then_some(i))
        .collect();
    // A choice learned for this query wins. Otherwise a recently used command
    // matching only an explanation must not displace a name/key match.
    result.sort_by_cached_key(|&i| {
        let rank = history.rank(query, &commands[i]);
        (
            rank.0 != 0,
            rank.0 != 0 && !commands[i].matches_primary_query(search),
            rank,
        )
    });
    result
}
