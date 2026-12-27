use super::*;
use crate::message;
use crate::score::note_view::note_off;
use crate::{edit, model::Track};

pub fn create_source(music: &mut Music) -> Result<usize, String> {
    let id = Catalog::read(music)?.fresh_id();
    let track = music.tracks.len();
    music.tracks.push(Track {
        events: vec![
            Event {
                tick: 0,
                delta: 0,
                status: 0xff,
                meta_type: 3,
                data: b"Init Saw".to_vec(),
            },
            event(
                0,
                &Record::Container(ContainerRecord {
                    version: VERSION,
                    id,
                }),
            ),
        ],
    });
    if music.format == 0 {
        music.format = 1;
    }
    Ok(track)
}
/// The storage tick after every pattern on `track`.
pub(super) fn free_tick(c: &Catalog, track: usize) -> Result<u64, String> {
    c.patterns
        .values()
        .filter(|p| p.track == track)
        .map(|p| {
            p.range()
                .and_then(|r| r.1.checked_add(1).ok_or(message::storage_overflow().into()))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|ends| ends.into_iter().max().unwrap_or(0))
}
/// An ordinary pattern of `id`'s container with the same meters and body as `id`.
pub fn same_normal(music: &Music, id: u64) -> Result<Option<u64>, String> {
    let c = Catalog::read(music)?;
    let p = c.patterns.get(&id).ok_or(message::missing_pattern())?;
    let body = |p: &Definition| -> Result<Vec<_>, String> {
        Ok(body::extract(&music.tracks[p.track].events, p.range()?)?
            .into_iter()
            .map(|e| (e.tick - p.tick, e.status, e.meta_type, e.data))
            .collect())
    };
    let wanted = body(p)?;
    for other in c.patterns.values() {
        if other.id != id
            && other.kind == Kind::Normal
            && other.track == p.track
            && other.meters == p.meters
            && body(other)? == wanted
        {
            return Ok(Some(other.id));
        }
    }
    Ok(None)
}
/// What places for pattern `id`: itself, or for a Loop an ordinary pattern of its body, made
/// when there is none.
pub fn placeable(music: &mut Music, id: u64) -> Result<u64, String> {
    let p = Catalog::read(music)?
        .patterns
        .remove(&id)
        .ok_or(message::missing_pattern())?;
    if p.kind != Kind::Loop {
        return Ok(id);
    }
    match same_normal(music, id)? {
        Some(normal) => Ok(normal),
        None => create(music, p.track, Some(id)),
    }
}
fn commit(music: &mut Music, next: Music) -> Result<(), String> {
    Catalog::read(&next)?;
    *music = next;
    Ok(())
}
pub fn create(music: &mut Music, source: usize, duplicate: Option<u64>) -> Result<u64, String> {
    let c = Catalog::read(music)?;
    if !c.sources.contains(&source) {
        return Err(crate::i18n::t("select_a_sound_container").into());
    }
    let tick = free_tick(&c, source)?;
    let id = c.fresh_id();
    let (kind, name, meters, mut events) = if let Some(original) = duplicate {
        let p = c
            .patterns
            .get(&original)
            .ok_or(message::missing_pattern())?;
        if p.track != source {
            return Err(crate::i18n::t("duplicate_stays_in_container").into());
        }
        let mut events = body::extract(&music.tracks[p.track].events, p.range()?)?;
        for e in &mut events {
            e.tick = tick
                .checked_add(e.tick - p.tick)
                .ok_or(message::storage_overflow())?;
        }
        // A container keeps one Loop, so its copy is an ordinary pattern.
        let (kind, name) = match p.kind {
            Kind::Loop => (Kind::Normal, format!("Pattern {}", c.patterns.len() + 1)),
            kind => (kind, format!("{} copy", p.name)),
        };
        (kind, name, p.meters.clone(), events)
    } else {
        let ticks = u64::from(music.division)
            .checked_mul(4)
            .filter(|_| music.division & 0x8000 == 0 && music.division > 0)
            .ok_or(message::pattern_requires_ppqn_timing())?;
        (
            Kind::Normal,
            format!("Pattern {}", c.patterns.len() + 1),
            vec![Meter {
                numerator: 4,
                exponent: 2,
                ticks,
            }],
            vec![],
        )
    };
    events.push(event(
        tick,
        &Record::Pattern(PatternRecord {
            version: VERSION,
            id,
            kind,
            name,
            meters,
        }),
    ));
    let mut next = music.clone();
    for e in events {
        edit::insert(&mut next.tracks[source], e);
    }
    edit::refresh_deltas(&mut next.tracks[source])?;
    commit(music, next)?;
    Ok(id)
}
/// An empty one-bar pattern of `kind`, named after it.
pub fn create_as(music: &mut Music, source: usize, kind: Kind) -> Result<u64, String> {
    let id = create(music, source, None)?;
    let meta = music.tracks[source]
        .events
        .iter_mut()
        .find(|e| matches!(record(e), Ok(Some(Record::Pattern(r))) if r.id == id))
        .ok_or(message::missing_definition())?;
    let Ok(Some(Record::Pattern(mut r))) = record(meta) else {
        return Err(message::missing_definition().into());
    };
    r.kind = kind;
    r.name = kind.label().into();
    *meta = event(meta.tick, &Record::Pattern(r));
    Ok(id)
}
pub fn delete(music: &mut Music, id: u64) -> Result<(), String> {
    let c = Catalog::read(music)?;
    let collection = crate::score::scene::read(music)?;
    if collection
        .song
        .iter()
        .any(|p| p.part == crate::score::scene::arrangement::PatternOrScene::Pattern(id))
        || collection
            .scenes
            .iter()
            .any(|s| s.cells.iter().any(|cell| cell.pattern == id))
    {
        return Err(crate::i18n::t("pattern_in_use").into());
    }
    let p = c.patterns.get(&id).ok_or(message::missing_pattern())?;
    let mut next = music.clone();
    remove(&mut next.tracks[p.track], p)?;
    commit(music, next)
}
pub(super) fn remove(track: &mut Track, p: &Definition) -> Result<(), String> {
    let range = p.range()?;
    track.events.retain(|e| {
        !(body::expression(e) && (range.0..=range.1).contains(&e.tick))
            && !matches!(record(e),Ok(Some(Record::Pattern(r))) if r.id == p.id)
    });
    edit::refresh_deltas(track)
}
/// Change storage location or ownership without changing the pattern ID or event bytes.
pub fn relocate(music: &mut Music, id: u64, container: u64, tick: u64) -> Result<(), String> {
    let c = Catalog::read(music)?;
    let p = c.patterns.get(&id).ok_or(message::missing_pattern())?;
    let dest = *c
        .tracks
        .get(&container)
        .filter(|t| c.sources.contains(t))
        .ok_or(message::missing_container())?;
    if p.track != dest
        && crate::score::drums::read(&music.tracks[p.track])?.is_some()
            != crate::score::drums::read(&music.tracks[dest])?.is_some()
    {
        return Err(crate::i18n::t("pattern_drum_rows_mismatch").into());
    }
    let mut events = body::extract(&music.tracks[p.track].events, p.range()?)?;
    super::automation::retarget(&mut events, container)?;
    for e in &mut events {
        e.tick = tick
            .checked_add(e.tick - p.tick)
            .ok_or(message::storage_overflow())?;
    }
    events.push(event(
        tick,
        &Record::Pattern(PatternRecord {
            version: VERSION,
            id,
            kind: p.kind,
            name: p.name.clone(),
            meters: p.meters.clone(),
        }),
    ));
    let mut next = music.clone();
    remove(&mut next.tracks[p.track], p)?;
    for e in events {
        edit::insert(&mut next.tracks[dest], e);
    }
    edit::refresh_deltas(&mut next.tracks[dest])?;
    if container != p.container {
        let index = Catalog::read(&next)?;
        super::render::expand(&next, &index, &[(id, 0)], p.length()?)?;
    }
    commit(music, next)
}
pub fn resize(music: &mut Music, id: u64, meters: Vec<Meter>) -> Result<(), String> {
    let c = Catalog::read(music)?;
    let p = c.patterns.get(&id).ok_or(message::missing_pattern())?;
    body::meter_music(&meters, music.division)?;
    let length = body::length(&meters)?;
    if body::extract(&music.tracks[p.track].events, p.range()?)?
        .iter()
        .any(|e| {
            e.tick - p.tick > length
                || (e.tick - p.tick == length && !crate::score::note_view::note_off(e))
        })
    {
        return Err(crate::i18n::t("pattern_content_exceeds_length").into());
    }
    let mut next = music.clone();
    let end = p
        .tick
        .checked_add(length)
        .ok_or(message::pattern_range_overflow())?;
    if c.patterns.values().any(|other| {
        other.id != id
            && other.track == p.track
            && other.range().is_ok_and(|r| p.tick <= r.1 && end >= r.0)
    }) {
        relocate(&mut next, id, p.container, free_tick(&c, p.track)?)?;
    }
    let meta = next.tracks[p.track]
        .events
        .iter_mut()
        .find(|e| matches!(record(e),Ok(Some(Record::Pattern(r))) if r.id == id))
        .ok_or(message::missing_definition())?;
    *meta = event(
        meta.tick,
        &Record::Pattern(PatternRecord {
            version: VERSION,
            id,
            kind: p.kind,
            name: p.name.clone(),
            meters,
        }),
    );
    let collection = crate::score::scene::read(&next)?;
    if collection.song.iter().any(|placement| {
        placement.part == crate::score::scene::arrangement::PatternOrScene::Pattern(id)
    }) {
        crate::score::scene::arrangement::commit(&mut next, &collection)?;
    }
    commit(music, next)
}
/// Gives pattern `id` the `meters` and adds `events` at ticks from `offset` into it.
pub(super) fn fill(
    music: &mut Music,
    id: u64,
    meters: Vec<Meter>,
    offset: u64,
    mut events: Vec<Event>,
) -> Result<(), String> {
    resize(music, id, meters)?;
    let p = Catalog::read(music)?.patterns[&id].clone();
    // Stable sorting retains Note Off / retrigger order at equal ticks.
    events.sort_by_key(|e| e.tick);
    for mut event in events {
        event.tick = p
            .tick
            .checked_add(offset)
            .and_then(|t| t.checked_add(event.tick))
            .ok_or(message::storage_overflow())?;
        edit::insert(&mut music.tracks[p.track], event);
    }
    edit::refresh_deltas(&mut music.tracks[p.track])?;
    Catalog::read(music)?;
    Ok(())
}
/// Replaces pattern `id`'s body with `kept` (ticks from the pattern start), moved earlier so the
/// first one starts the pattern, and shortens the pattern to the leading bars that hold them.
pub fn crop(music: &mut Music, id: u64, mut kept: Vec<Event>) -> Result<(), String> {
    let c = Catalog::read(music)?;
    let p = c.patterns.get(&id).ok_or(message::missing_pattern())?;
    let first = kept
        .iter()
        .map(|e| e.tick)
        .min()
        .ok_or(crate::i18n::t("select_events_to_keep"))?;
    for e in &mut kept {
        e.tick -= first;
    }
    let mut meters = vec![];
    let mut length = 0;
    for m in &p.meters {
        meters.push(m.clone());
        length += m.ticks;
        if kept
            .iter()
            .all(|e| e.tick < length || (e.tick == length && note_off(e)))
        {
            break;
        }
    }
    refill(music, p, meters, kept)
}
/// Replaces `p`'s body with `events` (ticks from its start) in `meters`.
pub(super) fn refill(
    music: &mut Music,
    p: &Definition,
    meters: Vec<Meter>,
    events: Vec<Event>,
) -> Result<(), String> {
    let (start, end) = p.range()?;
    let mut next = music.clone();
    next.tracks[p.track].events.retain(|e| {
        !(body::expression(e) && ((start..end).contains(&e.tick) || e.tick == end && note_off(e)))
    });
    fill(&mut next, p.id, meters, 0, events)?;
    commit(music, next)
}
