//! Loudness of the patches played by keys: each part is brought to the same loudness before its
//! track gain. A song keeps the balance of its tracks and has the master auto gain instead.
use super::Command;
use crate::play::patch_gain::AutoGain;

/// Words one block can hold without allocating: a Note Off or On per pitch, or the live words.
const WORDS: usize = 128;

pub(super) struct Patch {
    gain: AutoGain,
    /// The Note Ons and Offs of the block being rendered.
    pub words: Vec<u32>,
}

impl Patch {
    pub fn new(rate: u32) -> Self {
        Self {
            gain: AutoGain::new(rate),
            words: Vec::with_capacity(WORDS),
        }
    }

    pub fn word(&mut self, word: u32) {
        if self.words.len() < WORDS {
            self.words.push(word);
        }
    }

    /// The pitches a new command holds, by velocity; it releases the others.
    pub fn pressed(&mut self, velocities: &[u8; 128]) {
        for (pitch, &velocity) in velocities.iter().enumerate() {
            let status = if velocity > 0 {
                0x2090_0000
            } else {
                0x2080_0000
            };
            self.word(status | (pitch as u32) << 8 | u32::from(velocity & 0x7f));
        }
    }

    pub fn level(&mut self, audio: &mut [f32], channels: usize, percussion: bool) {
        let words = self.words.iter().copied();
        self.gain.process(audio, channels, words, percussion);
    }
}

/// Whether keys and not a song sound; a command of neither, a stop, leaves the tails to what
/// they sounded with, `before`.
pub(super) fn keys(command: &Command, before: bool) -> bool {
    let song = |part: &super::Part| part.sequence.is_some() || part.timeline.is_some();
    let held = |part: &super::Part| part.live.is_some() || part.velocities.iter().any(|&v| v != 0);
    !command.parts.iter().any(song) && (before || command.parts.iter().any(held))
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;
