//! Moves one Note Off; its Note On and every other event keep their ticks.
use crate::message;
use crate::{
    edit::relocate::{pairs, relocate},
    model::Track,
    score::note_view::note_on,
};

/// Gives the Note On at `on` a length of `duration` ticks.
pub fn set_duration(track: &mut Track, on: usize, duration: u64) -> Result<(), String> {
    let events = &track.events;
    if !events.get(on).is_some_and(note_on) {
        return Err(message::not_a_note_on().into());
    }
    if duration == 0 {
        return Err(message::the_duration_must_be_at_least_1_tick().into());
    }
    let off = pairs(events.iter())[on].ok_or(message::this_note_has_no_note_off())?;
    let tick = events[on]
        .tick
        .checked_add(duration)
        .ok_or(crate::i18n::t("length_too_large"))?;
    relocate(track, off, tick)
}

#[cfg(test)]
mod tests;
