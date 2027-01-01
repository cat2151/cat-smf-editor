//! 再生と音声: 再生範囲・transport・試聴・mixer・トラック音量。
pub(crate) mod analysis;
pub(crate) mod arrangement;
mod audio_diagnostics;
pub(crate) mod audio_sequence;
pub(crate) mod audition;
mod audition_native;
mod auto_gain;
pub(crate) mod automation;
mod event_timeline;
mod instance_cache;
mod layer_render;
pub(crate) mod mascot;
pub(crate) mod mixer;
#[path = "../../../cat-plugin-player/shared/auto_gain.rs"]
mod patch_gain;
pub(crate) mod playback;
pub(crate) mod render_wav;
pub(crate) mod selection_playback;
mod sequence_seek;
pub(crate) mod sung;
pub(crate) mod track_volume;
pub(crate) mod transport;
pub(crate) mod wav;

#[cfg(test)]
mod macro_curve_native_tests;
#[cfg(test)]
mod macro_native_tests;
