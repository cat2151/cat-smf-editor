//! Detect the MML half without letting the permissive MML parser consume lyric text.
use cat_smf_editor::message;
use cat_smf_editor::{edit::mml, model::Music};
use voicevox_voices::phrase::split;

pub(super) fn replace<'a>(
    music: &mut Music,
    track: usize,
    range: (u64, u64),
    text: &'a str,
) -> Result<&'a str, String> {
    let (input, lyrics) = split(text)?;
    let channel = mml::channel(
        music.tracks.get(track).ok_or(message::invalid_track())?,
        None,
    );
    mml::replace_measure(music, track, range, channel, input)?;
    // Old lyrics on surviving ticks must not leak into a shorter replacement.
    music.tracks[track].events.retain(|e| {
        !(e.status == 0xff && e.meta_type == 5 && (range.0..range.1).contains(&e.tick))
    });
    Ok(lyrics)
}
