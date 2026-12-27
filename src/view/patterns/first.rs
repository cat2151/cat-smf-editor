//! Container selection precedes creation; cancellation does not mutate the song.
use super::*;
use cat_smf_editor::message;
use eframe::egui::{self, Key};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Choice {
    Kit,
    /// Both initial containers are created together; `true` starts in Drums.
    Initial(bool),
    Container(u64),
    /// Another container of the kind; `true` is Drums.
    New(bool),
}
pub(super) struct Pending {
    /// Only the first creation hides the existing state; later choices keep Song as it was.
    previous: Option<Box<State>>,
    pub(super) choices: Vec<(Choice, String)>,
    selected: usize,
    initial: bool,
}
/// A new container is offered only once every container of that kind holds notes,
/// so an unused one is reused instead of piling up tracks and instances.
pub(super) fn choices(a: &App) -> Result<Vec<(Choice, String)>, String> {
    let l = a.loaded.as_ref().ok_or(message::no_smf_loaded())?;
    let m = &l.music;
    let c = cat_smf_editor::score::pattern::Catalog::read(m)?;
    if c.sources.is_empty() {
        return Ok(vec![
            (Choice::Initial(false), "Surge XT / Init Saw".into()),
            (Choice::Initial(true), "Drums".into()),
            (Choice::Kit, "Drum kit".into()),
        ]);
    }
    let mut v: Vec<_> = c
        .tracks
        .iter()
        .filter(|(_, t)| c.sources.contains(t))
        .map(|(&id, &t)| (t, id))
        .collect();
    v.sort();
    let drums = |t: usize| l.patches.get(t).is_some_and(|p| p.drums.is_some());
    let empty = |kind: bool| {
        v.iter().any(|&(t, _)| {
            drums(t) == kind
                && l.patches[t].kit.is_none()
                && !m.tracks[t]
                    .events
                    .iter()
                    .any(cat_smf_editor::score::note_view::note_on)
        })
    };
    let mut out: Vec<_> = v
        .iter()
        .map(|&(t, id)| {
            (
                Choice::Container(id),
                cat_smf_editor::score::pattern::container_name(m, id, t),
            )
        })
        .collect();
    for (kind, name) in [
        (false, cat_smf_editor::i18n::t("song_new_surge")),
        (true, cat_smf_editor::i18n::t("song_new_drums")),
    ] {
        if !empty(kind) {
            out.push((Choice::New(kind), name.into()));
        }
    }
    out.push((Choice::Kit, cat_smf_editor::i18n::t("song_new_kit").into()));
    Ok(out)
}
pub(super) fn open(a: &mut App) -> Result<(), String> {
    let choices = choices(a)?;
    let initial = matches!(choices[0].0, Choice::Initial(_));
    let selected = choices
        .iter()
        .position(|(c, _)| {
            a.patterns
                .container
                .is_some_and(|id| *c == Choice::Container(id))
        })
        .unwrap_or(0);
    let previous = initial.then(|| Box::new(std::mem::take(&mut a.patterns)));
    a.patterns.first = Some(Pending {
        previous,
        choices,
        selected,
        initial,
    });
    Ok(())
}
fn edit(a: &mut App, ctx: &egui::Context) {
    let Some(p) = a.patterns.first.take() else {
        return;
    };
    if p.choices[p.selected].0 == Choice::Kit {
        if let Some(previous) = p.previous {
            a.patterns = *previous;
        }
        crate::player::kit_selection::open(a, true, true);
        return;
    }
    let result = match p.choices[p.selected].0 {
        Choice::Kit => unreachable!(),
        Choice::Initial(drums) => library::initialize(a, drums),
        Choice::Container(id) => library::create_for_container(a, id),
        Choice::New(drums) => library::add_container(a, drums),
    };
    match result {
        Ok(()) => library::input(a, ctx),
        Err(error) => {
            a.patterns.first = Some(p);
            a.patterns.error = Some(error);
        }
    }
}
fn back(a: &mut App) {
    let Some(p) = a.patterns.first.take() else {
        return;
    };
    if let Some(previous) = p.previous {
        a.patterns = *previous;
        a.patterns.edit_song = a.song_id;
    }
    refresh(a);
}
fn movement(a: &mut App, delta: isize) {
    if let Some(p) = &mut a.patterns.first {
        p.selected = p
            .selected
            .saturating_add_signed(delta)
            .min(p.choices.len().saturating_sub(1));
    }
}
pub(super) fn collect(s: Screen, out: &mut Vec<Command>) {
    out.push(Command::plain(s, "first-pattern.edit", &[Key::Enter], edit));
    out.push(Command::plain(
        s,
        "first-pattern.back",
        &[Key::Escape],
        |a, _| back(a),
    ));
    for (key, delta) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
        out.push(Command::plain(
            s,
            if delta < 0 {
                "first-pattern.container-prev"
            } else {
                "first-pattern.container-next"
            },
            &[key],
            move |a, _| movement(a, delta),
        ));
    }
}
pub(super) fn show(a: &mut App, ctx: &egui::Context) {
    let mut action = None;
    crate::view::presentation::modal(ctx, egui::Id::unique("first-pattern")).show(ctx, |ui| {
        if let Some(p) = &mut a.patterns.first {
            if p.initial {
                ui.heading(cat_smf_editor::i18n::t("song_choose_instrument"));
            }
            for (i, (_, name)) in p.choices.iter().enumerate() {
                if ui.selectable_label(p.selected == i, name).clicked() {
                    p.selected = i;
                }
            }
        }
        if let Some(error) = &a.patterns.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.horizontal(|ui| {
            for (label, confirm) in [("Enter: Create", true), ("Esc: Cancel", false)] {
                let response = ui.button(label);
                #[cfg(test)]
                ctx.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::unique(("first-pattern-button", confirm)),
                        response.rect,
                    )
                });
                if response.clicked() {
                    action = Some(confirm);
                }
            }
        });
    });
    if let Some(confirm) = action {
        if confirm {
            edit(a, ctx);
        } else {
            back(a);
        }
        super::super::comma_menu::swallow(ctx);
    }
}
#[cfg(test)]
mod tests;
