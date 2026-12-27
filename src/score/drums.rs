//! Four GM lanes; the score keeps GM pitches and the renderer maps each lane.
use crate::message;
use crate::{
    edit,
    model::{Event, Track},
    score::note_view::note_on,
};
use serde::{Deserialize, Serialize};

pub const PREFIX: &[u8] = b"\x7dcat-smf-editor\0drums\0";
pub const NOTES: [u8; 4] = [36, 38, 42, 39];
pub const NAMES: [&str; 4] = ["Kick", "Snare", "Hi-Hat", "Percussion"];

#[cfg(test)]
mod measure_tests;
mod measures;
mod patterns;
pub use measures::{Measure, rebuild, toggle_measure};
pub(crate) use patterns::{pattern_body, rebuild as rebuild_patterns};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub layer: u64,
    pub output: u8,
    #[serde(default = "default_velocity")]
    pub velocity: u8,
    #[serde(default)]
    pub swing_enabled: bool,
    #[serde(default = "default_swing")]
    pub swing: u8,
}

const fn default_velocity() -> u8 {
    100
}
const fn default_swing() -> u8 {
    50
}

impl Row {
    /// Warp pairs of sixteenth notes, keeping pair boundaries fixed.
    pub fn swung_tick(&self, tick: f64, division: u16) -> f64 {
        if !self.swing_enabled || self.swing == 50 || division < 4 || division & 0x8000 != 0 {
            return tick;
        }
        let pair = f64::from(division) / 2.0;
        let start = (tick / pair).floor() * pair;
        let position = (tick - start) / pair;
        // The displayed shuffle preset is the exact triplet ratio.
        let ratio = if self.swing == 66 {
            2.0 / 3.0
        } else {
            f64::from(self.swing) / 100.0
        };
        start
            + pair
                * if position <= 0.5 {
                    position * 2.0 * ratio
                } else {
                    ratio + (position - 0.5) * 2.0 * (1.0 - ratio)
                }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub version: u8,
    pub rows: [Row; 4],
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            rows: std::array::from_fn(|i| Row {
                layer: i as u64 + 1,
                output: 60,
                velocity: default_velocity(),
                swing_enabled: false,
                swing: default_swing(),
            }),
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.rows.iter().any(|r| {
                r.layer == 0
                    || r.output > 127
                    || !(1..=127).contains(&r.velocity)
                    || !(1..=99).contains(&r.swing)
            })
            || self
                .rows
                .iter()
                .enumerate()
                .any(|(i, r)| self.rows[..i].iter().any(|p| p.layer == r.layer))
        {
            return Err(crate::i18n::t("drum_sequencer_settings_invalid").into());
        }
        Ok(())
    }
    pub fn pitch(&self, layer: u64, input: u8) -> Option<u8> {
        self.rows
            .iter()
            .enumerate()
            .find(|(i, r)| r.layer == layer && NOTES[*i] == input)
            .map(|(_, r)| r.output)
    }
    pub fn validate_layers(
        &self,
        layers: &[crate::instrument_layers::Layer],
    ) -> Result<(), String> {
        self.validate()?;
        if layers.len() != 4
            || self
                .rows
                .iter()
                .any(|r| !layers.iter().any(|l| l.id == r.layer))
        {
            return Err(crate::i18n::t("drum_sequencer_requires_4_rows").into());
        }
        Ok(())
    }
}
pub(crate) fn owned(e: &Event) -> bool {
    e.status == 0xff && e.meta_type == 0x7f && e.data.starts_with(PREFIX)
}
pub fn read(track: &Track) -> Result<Option<Settings>, String> {
    let mut found = None;
    for e in track.events.iter().filter(|e| owned(e)) {
        if found.is_some() || e.tick != 0 || e.data.len() > 4096 {
            return Err(crate::i18n::t("drum_metadata_invalid").into());
        }
        let settings: Settings =
            serde_json::from_slice(&e.data[PREFIX.len()..]).map_err(|e| e.to_string())?;
        settings.validate()?;
        found = Some(settings);
    }
    Ok(found)
}
pub fn write(track: &mut Track, settings: Option<&Settings>) -> Result<(), String> {
    read(track)?;
    if let Some(s) = settings {
        s.validate()?;
    }
    let mut next = track.clone();
    next.events.retain(|e| !owned(e));
    if let Some(s) = settings {
        let mut data = PREFIX.to_vec();
        data.extend(serde_json::to_vec(s).map_err(|e| e.to_string())?);
        next.events.insert(
            0,
            Event {
                tick: 0,
                delta: 0,
                status: 0xff,
                meta_type: 0x7f,
                data,
            },
        );
    }
    edit::refresh_deltas(&mut next)?;
    *track = next;
    Ok(())
}

/// Rational boundaries avoid accumulating rounding error for PPQN not divisible by four.
pub fn tick(division: u16, step: u64) -> Result<u64, String> {
    if division < 4 || division & 0x8000 != 0 {
        return Err(crate::i18n::t("drum_editing_requires_ppqn_4").into());
    }
    step.checked_mul(u64::from(division))
        .map(|v| v / 4)
        .ok_or(crate::i18n::t("drum_step_exceeds_tick_range").into())
}
pub fn active(track: &Track, division: u16, row: usize, step: u64) -> bool {
    let (Ok(start), Ok(end)) = (tick(division, step), tick(division, step.saturating_add(1)))
    else {
        return false;
    };
    track
        .events
        .iter()
        .any(|e| note_on(e) && e.data[0] == NOTES[row] && e.tick >= start && e.tick < end)
}
pub fn toggle(track: &mut Track, division: u16, row: usize, step: u64) -> Result<(), String> {
    let pitch = *NOTES.get(row).ok_or(message::invalid_drum_row())?;
    let start = tick(division, step)?;
    let end = tick(
        division,
        step.checked_add(1).ok_or(message::drum_step_overflow())?,
    )?;
    let remove: Vec<_> = track
        .events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            (note_on(e) && e.data[0] == pitch && e.tick >= start && e.tick < end).then_some(i)
        })
        .collect();
    if !remove.is_empty() {
        edit::event_range::delete(track, &remove, true)?;
    } else {
        edit::insert(
            track,
            Event {
                tick: start,
                delta: 0,
                status: 0x99,
                meta_type: 0,
                data: vec![pitch, read(track)?.map_or(100, |s| s.rows[row].velocity)],
            },
        );
        let eot = track
            .events
            .pop_if(|e| e.status == 0xff && e.meta_type == 0x2f);
        // A newly inserted off must precede an existing next-step on of the same pitch.
        let at = track.events.partition_point(|e| e.tick < end);
        track.events.insert(
            at,
            Event {
                tick: end,
                delta: 0,
                status: 0x89,
                meta_type: 0,
                data: vec![pitch, 0],
            },
        );
        if let Some(mut eot) = eot {
            eot.tick = eot.tick.max(end);
            track.events.push(eot);
        }
    }
    edit::refresh_deltas(track)
}

#[cfg(test)]
mod pattern_tests;
#[cfg(test)]
mod tests;
