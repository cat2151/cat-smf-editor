use super::super::{Mixer, Part};
use super::*;
use crate::play::{
    audio_sequence::{Note, Sequence},
    layer_render::{Effect, Instrument, Render},
};
use cat_smf_editor::instrument_layers::Layer;
use std::sync::{Arc, atomic::AtomicBool};

const RATE: u32 = 48_000;

/// A constant level while a pitch is down.
struct Tone(f32);
impl Instrument for Tone {
    fn render(&mut self, v: &[u8; 128], _: &[u64; 128], _: i32, out: &mut [f32], _: usize) -> bool {
        out.fill(if v.iter().any(|&v| v != 0) {
            self.0
        } else {
            0.0
        });
        true
    }
}
struct Dry;
impl Effect for Dry {
    fn apply(&mut self, _: &mut [f32], _: usize) -> bool {
        true
    }
}

fn key() -> Part {
    let mut part = Part::default();
    part.velocities[60] = 100;
    part.durations[60] = u64::MAX;
    part
}

/// The level after half a second of `part` on a patch of `level`, and the loudest sample.
fn heard(level: f32, part: Part, gain: f32, auto_gain_disabled: bool) -> (f32, f32) {
    let mut renders = [Render::new(
        vec![(Tone(level), Layer::default())],
        None::<Dry>,
    )];
    let command = Command {
        generation: 1,
        parts: Arc::new(vec![part]),
        gains: Arc::new(vec![gain]),
        auto_gain_disabled,
        ..Command::default()
    };
    let failed = AtomicBool::new(false);
    let mut mixer = Mixer::new(RATE, 2, 1, None);
    let (mut last, mut peak) = (0.0, 0.0f32);
    for _ in 0..50 {
        let out = mixer.render_block(&mut renders, &command, 480, &failed);
        peak = out.iter().fold(peak, |peak, s| peak.max(s.abs()));
        last = out[out.len() - 1];
    }
    (last, peak)
}

#[test]
fn keys_play_quiet_and_loud_patches_equally_loud_under_the_track_gain() {
    let (quiet, _) = heard(0.02, key(), 1.0, false);
    let (loud, _) = heard(1.0, key(), 1.0, false);
    let (faded, _) = heard(1.0, key(), 0.5, false);
    assert!((quiet / loud - 1.0).abs() < 0.05, "{quiet} {loud}");
    assert!((faded / loud - 0.5).abs() < 0.01, "{faded} {loud}");
}

#[test]
fn the_switch_leaves_the_patch_as_it_is_but_nothing_passes_the_ceiling() {
    assert_eq!(heard(0.02, key(), 1.0, true).0, 0.02);
    assert!(heard(4.0, key(), 1.0, true).1 < 0.892);
}

#[test]
fn a_song_keeps_the_balance_of_its_tracks_and_a_stop_leaves_the_tails() {
    let song = Part {
        sequence: Some(Arc::new(Sequence::new(
            vec![Note {
                start: 0.0,
                duration: 1.0,
                pitch: 60,
                velocity: 100,
            }],
            1.0,
        ))),
        ..Part::default()
    };
    let command = |parts| Command {
        parts: Arc::new(parts),
        ..Command::default()
    };
    assert!(!keys(&command(vec![song.clone(), Part::default()]), true));
    assert!(keys(&command(vec![Part::default(), key()]), false));
    for before in [false, true] {
        assert_eq!(keys(&command(vec![Part::default()]), before), before);
    }
}
