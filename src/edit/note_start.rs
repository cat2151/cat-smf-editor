//! Moves one Note On; its Note Off and every other event keep their ticks.
use crate::message;
use crate::{
    edit::relocate::{pairs, relocate},
    model::Track,
    score::note_view::note_on,
};

pub fn move_start(track: &mut Track, on: usize, tick: u64) -> Result<(), String> {
    let events = &track.events;
    if !events.get(on).is_some_and(note_on) {
        return Err(message::not_a_note_on().into());
    }
    let off = pairs(events.iter())[on].ok_or(message::this_note_has_no_note_off())?;
    if tick >= events[off].tick {
        return Err(crate::i18n::t("start_before_note_off").into());
    }
    relocate(track, on, tick)
}

#[cfg(test)]
mod tests;
