use super::*;
use crate::message;
pub fn scene(m: &mut Music, id: u64, meters: Vec<Meter>) -> Result<(), String> {
    crate::score::pattern::body::meter_music(&meters, m.division)?;
    let mut c = read(m)?;
    c.scenes
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or(crate::i18n::t("scene_not_found"))?
        .meters = meters;
    write(m, &c)
}
pub fn song(m: &mut Music, measures: u64) -> Result<(), String> {
    let mut c = read(m)?;
    c.song_length = if measures == 0 {
        0
    } else {
        let time = MusicalTime::new(m);
        same_measure::bounds(
            time.map(0).ok_or(message::missing_song_meter())?,
            measures.into(),
        )?
        .1
    };
    write(m, &c)
}
