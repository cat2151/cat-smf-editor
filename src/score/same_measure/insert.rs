use super::*;
use crate::message;

/// Validate the whole batch before exposing any changes to the caller.
pub fn insert(
    music: &mut Music,
    track: usize,
    first: u64,
    last: u64,
    destination: u64,
) -> Result<(), String> {
    if crate::score::pattern::is_source(music, track) {
        return Err(crate::i18n::t("select_a_normal_track").into());
    }
    if first == 0 || last < first || destination == 0 {
        return Err(crate::i18n::t("invalid_measure_range").into());
    }
    let count = last - first;
    let final_destination = destination
        .checked_add(count)
        .ok_or(message::measure_overflow())?;
    if first <= final_destination && destination <= last {
        return Err(crate::i18n::t("source_and_destination_overlap").into());
    }
    let mut next = music.clone();
    let time = MusicalTime::new(music);
    let map = time
        .map(track)
        .ok_or(message::same_measure_requires_ppqn_timing())?;
    let target = next.tracks.get_mut(track).ok_or(message::missing_track())?;
    for offset in 0..=count {
        let tick = bounds(map, u128::from(destination + offset))?.0;
        crate::edit::insert(target, event(tick, first + offset));
    }
    crate::edit::refresh_deltas(target)?;
    validate(&next)?;
    *music = next;
    Ok(())
}
