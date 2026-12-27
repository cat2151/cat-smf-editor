//! 画面に出るエラー文のうち、2か所以上で使う文。1か所でしか使わない文は使う場所に書く。
//!
//! 文そのものは `locales/` にあり、関数名がキーになる。

use std::fmt::{Debug, Display};

use crate::i18n::{render, t};

macro_rules! texts {
    ($($name:ident),* $(,)?) => {
        $(pub fn $name() -> &'static str {
            t(stringify!($name))
        })*
        #[cfg(test)]
        const TEXTS: &[fn() -> &'static str] = &[$($name),*];
    };
}

texts!(
    arrangement_input_target_changed,
    audio_device_did_not_start_playback,
    a_tempo_curve_requires_smf_format_1,
    cannot_open_recording_instrument,
    backup_directory_is_unavailable,
    drum_step_overflow,
    edit_pattern_from_destination_track,
    invalid,
    invalid_destination_lane,
    invalid_drum_row,
    invalid_event,
    invalid_reference_tempo_bpm,
    invalid_scene_measure,
    invalid_track,
    invalid_track_volume,
    layer_was_removed,
    loop_is_not_placed,
    master_effects_require_smf_format_1,
    measure_overflow,
    midi_note_must_be_0_127,
    missing_container,
    missing_container_sound,
    missing_definition,
    missing_edit_scene,
    missing_instrument_layer,
    missing_measure_end,
    missing_measure_map,
    missing_measure_start,
    missing_pattern,
    missing_pattern_meter,
    missing_placement,
    missing_scene,
    missing_scene_pattern,
    missing_song_meter,
    missing_sound_container,
    missing_track,
    note_crosses_measure_boundary,
    not_a_note_on,
    not_a_parameter_track,
    no_audio_output_device,
    no_drum_settings,
    no_notes,
    no_smf_loaded,
    no_song,
    no_such_track,
    parameter_control_must_be_finite,
    parameter_disappeared,
    parameter_instrument_unavailable,
    parameter_owner_changed,
    parameter_value_is_outside_its_native_range,
    parameter_instance_changed,
    parameter_target_changed,
    pattern_edit_target_no_longer_exists,
    pattern_range_overflow,
    pattern_requires_ppqn_timing,
    recording_exceeds_the_pattern_measure_limit,
    recording_is_empty,
    recording_requires_a_positive_tempo,
    recording_requires_ppqn_timing,
    recording_time_overflow,
    reference_tempo_requires_format_1_track_0,
    same_measure_requires_ppqn_timing,
    scene_length_overflow,
    select_a_container,
    select_a_pattern_or_scene,
    select_a_scene,
    select_the_chord_guide_track,
    storage_overflow,
    the_duration_must_be_at_least_1_tick,
    this_note_has_no_note_off,
    this_patch_has_no_routed_macros,
    tick_overflow,
    too_many_smf_tracks,
    track_was_removed,
    trill_interval_below_tick_resolution,
    unknown_trill,
    voicevox_engine_is_not_set,
);

fn error_text(key: &str, error: impl Display) -> String {
    render(key, &[("error", &error.to_string())])
}

pub fn audio(error: impl Display) -> String {
    error_text("audio", error)
}

pub fn audio_automation_refresh(error: impl Display) -> String {
    error_text("audio_automation_refresh", error)
}

pub fn automation(error: impl Display) -> String {
    error_text("automation", error)
}

pub fn cannot_inspect_macro_routing(instrument: impl Display) -> String {
    render(
        "cannot_inspect_macro_routing",
        &[("instrument", &instrument.to_string())],
    )
}

fn path_error(key: &str, path: impl Display, error: impl Display) -> String {
    render(
        key,
        &[("path", &path.to_string()), ("error", &error.to_string())],
    )
}

pub fn cannot_read(path: impl Display, error: impl Display) -> String {
    path_error("cannot_read", path, error)
}

pub fn cannot_save(path: impl Display, error: impl Display) -> String {
    path_error("cannot_save", path, error)
}

pub fn cannot_scan(path: impl Display, error: impl Display) -> String {
    path_error("cannot_scan", path, error)
}

pub fn invalid_value(error: impl Display) -> String {
    error_text("invalid_value", error)
}

pub fn master(error: impl Display) -> String {
    format!("Master: {error}")
}

pub fn track_error(number: impl Display, error: impl Display) -> String {
    format!("Track {number}: {error}")
}

pub fn unsupported_audio_format(format: impl Debug) -> String {
    render(
        "unsupported_audio_format",
        &[("format", &format!("{format:?}"))],
    )
}

#[cfg(test)]
mod tests;
