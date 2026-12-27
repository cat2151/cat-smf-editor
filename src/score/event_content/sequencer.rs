//! The editor's own sequencer-specific payloads, named by what they restore.
use super::Part;
use crate::message;
use crate::{
    app_meta, chain_settings,
    edit::tempo_curve::{self, Curve},
    instrument_layers, master_effects, master_references,
    score::layer_track::DEFAULT_LABEL,
};

pub(super) fn parts(data: &[u8]) -> Option<Vec<Part>> {
    let (kind, value) = if let Some(value) = data.strip_prefix(crate::score::chord_guide::ROLE) {
        (
            "Track role",
            if value == [1] {
                "Chord guide"
            } else {
                message::invalid()
            }
            .into(),
        )
    } else if data.starts_with(crate::score::chord_guide::CHORD) {
        (
            "Chord",
            crate::score::chord_guide::chord_text(data)
                .unwrap_or(message::invalid())
                .to_owned(),
        )
    } else if data.starts_with(crate::score::performance::PREFIX) {
        (
            "Performance parameter",
            crate::score::performance::describe(data),
        )
    } else if data.starts_with(crate::score::performance::OWNER) {
        (
            "Performance owner",
            if data.strip_prefix(crate::score::performance::OWNER) == Some(&[1][..]) {
                "Container".into()
            } else {
                message::invalid().into()
            },
        )
    } else if data.starts_with(crate::score::pattern::automation::PREFIX) {
        (
            "Pattern parameter",
            crate::score::pattern::automation::describe(data),
        )
    } else if data.starts_with(crate::score::pattern::automation::BASELINES) {
        (
            "Pattern container baselines",
            crate::score::pattern::automation::describe_baselines(data),
        )
    } else if data.starts_with(crate::score::scene::PREFIX) {
        ("Scenes", crate::score::scene::describe(data))
    } else if data.starts_with(crate::score::pattern::CONTAINER_PREFIX) {
        ("Pattern container", crate::score::pattern::describe(data))
    } else if data.starts_with(crate::score::pattern::PREFIX) {
        ("Pattern", crate::score::pattern::describe(data))
    } else if data.starts_with(crate::score::same_measure::PREFIX) {
        let event = crate::model::Event {
            tick: 0,
            delta: 0,
            status: 0xff,
            meta_type: 0x7f,
            data: data.to_vec(),
        };
        (
            "Same measure",
            crate::score::same_measure::reference(&event)
                .map(|m| m.unwrap().to_string())
                .unwrap_or_else(crate::message::invalid_value),
        )
    } else if let Some(value) = data.strip_prefix(app_meta::TRACK_VOLUME) {
        ("Track volume", volume(value))
    } else if let Some(value) = data.strip_prefix(app_meta::AUTO_SAVE) {
        let state = if value == b"\x01\x01" {
            "On"
        } else {
            message::invalid()
        };
        ("Auto save", state.into())
    } else if let Some(json) = data.strip_prefix(crate::voicevox::voice::PREFIX) {
        (
            "VOICEVOX voice",
            serde_json::from_slice::<crate::voicevox::Voice>(json)
                .map(|v| v.label())
                .unwrap_or_else(|_| message::invalid().into()),
        )
    } else if let Some(json) = data.strip_prefix(crate::score::macro_values::PREFIX) {
        (
            "Macro values",
            serde_json::from_slice::<crate::score::macro_values::Values>(json)
                .map(|v| {
                    let mut parts = v
                        .parameters
                        .iter()
                        .map(|c| {
                            format!(
                                "Layer {} / {}: {:.3}",
                                c.target.layer,
                                c.name,
                                c.points.first().map_or(0.0, |p| p.value)
                            )
                        })
                        .collect::<Vec<_>>();
                    for set in &v.variations {
                        for (i, snapshot) in set.snapshots.iter().enumerate() {
                            parts.push(format!(
                                "Layer {} / Variation {}{}: {}",
                                set.layer,
                                i + 1,
                                if i == set.selected { " (active)" } else { "" },
                                snapshot
                                    .iter()
                                    .map(|c| format!(
                                        "{}: {:.3}",
                                        c.name,
                                        c.points.first().map_or(0.0, |p| p.value)
                                    ))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ));
                        }
                    }
                    parts.join(" · ")
                })
                .unwrap_or_else(|_| message::invalid().into()),
        )
    } else if let Some(json) = data.strip_prefix(crate::score::macro_curve::PREFIX) {
        (
            "Macro variation curve",
            crate::score::macro_curve::describe(json),
        )
    } else if let Some(json) = data.strip_prefix(tempo_curve::PREFIX) {
        ("Tempo curve", tempo(json))
    } else if let Some(json) = data.strip_prefix(crate::edit::parameter_curve::GROUP_PREFIX) {
        ("Instance group", group(json))
    } else if let Some(json) = data.strip_prefix(crate::edit::parameter_curve::PREFIX) {
        ("Parameter curve", parameter(json))
    } else if let Some(json) = data.strip_prefix(crate::score::drums::PREFIX) {
        (
            "Drum sequencer",
            serde_json::from_slice::<crate::score::drums::Settings>(json)
                .map(|s| {
                    s.rows
                        .iter()
                        .enumerate()
                        .map(|(i, r)| {
                            format!(
                                "{}: GM {} → {} / Layer {} / Velocity {} / Swing {} ({}%)",
                                crate::score::drums::NAMES[i],
                                crate::score::drums::NOTES[i],
                                r.output,
                                r.layer,
                                r.velocity,
                                if r.swing_enabled { "On" } else { "Off" },
                                r.swing
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_else(|_| message::invalid().into()),
        )
    } else if let Some(json) = data.strip_prefix(instrument_layers::PREFIX) {
        ("Instrument layers", references(json, true))
    } else if let Some(json) = data.strip_prefix(master_references::PREFIX) {
        ("Master effects", references(json, false))
    } else if data.starts_with(chain_settings::PREFIX) {
        // Plugin states make these large; their size is what matters, not their bytes.
        (
            "Track chain with plugin states",
            format!("{} bytes", data.len()),
        )
    } else if data.starts_with(master_effects::PREFIX) {
        (
            "Master effects with plugin states",
            format!("{} bytes", data.len()),
        )
    } else {
        return None;
    };
    Some(super::field(kind, ": ", value))
}

fn group(json: &[u8]) -> String {
    match serde_json::from_slice::<crate::edit::parameter_curve::Group>(json) {
        Ok(group) if group.version == 1 && group.id != 0 => format!("{}", group.id),
        _ => message::invalid().into(),
    }
}

fn parameter(json: &[u8]) -> String {
    match serde_json::from_slice::<crate::edit::parameter_curve::Curve>(json)
        .map_err(|e| e.to_string())
        .and_then(|c| c.validate().map(|()| c))
    {
        Ok(curve) => format!(
            "{} / {} · group {} · layer {} · {} {} · {} · {:?} [{}, {}] · points {} · controls {}",
            curve.path,
            curve.name,
            curve.target.group,
            curve.target.layer,
            curve.target.plugin_format,
            curve.target.plugin_id,
            curve.target.parameter_id,
            curve.value_space,
            curve.minimum,
            curve.maximum,
            if curve.points.is_empty() {
                "empty".into()
            } else {
                curve
                    .points
                    .iter()
                    .map(|p| format!("{}: {}", p.tick, p.value))
                    .collect::<Vec<_>>()
                    .join(" → ")
            },
            curve
                .controls
                .iter()
                .map(|p| format!("{}: {}", p.tick, p.value))
                .collect::<Vec<_>>()
                .join(" → ")
        ),
        Err(error) => message::invalid_value(error),
    }
}

// Schema version 1, then the gain as little-endian f32.
fn volume(value: &[u8]) -> String {
    match value {
        [1, gain @ ..] if gain.len() == 4 => {
            let gain = f32::from_le_bytes(gain.try_into().unwrap());
            format!("{:+.1} dB", 20.0 * gain.log10())
        }
        _ => message::invalid().into(),
    }
}

fn tempo(json: &[u8]) -> String {
    match serde_json::from_slice::<Curve>(json)
        .map_err(|e| e.to_string())
        .and_then(|c| c.validate().map(|()| c))
    {
        Ok(curve) => {
            curve
                .points
                .iter()
                .map(|p| format!("{:.2}", p.bpm))
                .collect::<Vec<_>>()
                .join(" → ")
                + " BPM"
        }
        Err(error) => message::invalid_value(error),
    }
}

fn references(json: &[u8], layers: bool) -> String {
    let settings = match serde_json::from_slice::<instrument_layers::Settings>(json)
        .map_err(|e| e.to_string())
        .and_then(|s| s.validate_portable().map(|()| s))
    {
        Ok(settings) => settings,
        Err(error) => return message::invalid_value(error),
    };
    let mut items = Vec::new();
    if layers {
        items.push(
            settings
                .layers
                .iter()
                .map(layer)
                .collect::<Vec<_>>()
                .join(" + "),
        );
    }
    if layers && let Some(kit) = &settings.kit {
        for (note, swing) in &kit.swing {
            items.push(format!(
                "Drum kit note {note} / Swing {}% / {}",
                swing.amount,
                if swing.enabled { "On" } else { "Off" }
            ));
        }
        if !kit.muted.is_empty() {
            items.push(format!(
                "Drum kit mute: {}",
                kit.muted
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        items.push(format!(
            "Drum kit layer {}: {}",
            kit.layer,
            kit.notes
                .iter()
                .map(|n| format!("{} {} / Velocity {}", n.note, n.name, n.velocity))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        if let Some(rows) = &kit.rows {
            items.push(format!(
                "Rows: {}",
                rows.iter()
                    .map(|n| n.map_or("—".into(), |n| n.to_string()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    if !settings.effects.is_empty() {
        let effects = settings
            .effects
            .iter()
            .map(|e| {
                if e.bypass {
                    format!("{} (Bypass)", e.patch.display)
                } else {
                    e.patch.display.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" → ");
        items.push(if layers {
            format!("Effects {effects}")
        } else {
            effects
        });
    }
    items.join(" · ")
}

fn layer(layer: &instrument_layers::Layer) -> String {
    let name = layer.patch.as_ref().map_or(DEFAULT_LABEL, |p| &p.display);
    let details: Vec<String> = [
        (layer.octave != 0).then(|| format!("{:+} oct", layer.octave)),
        (layer.volume_db != 0.0).then(|| format!("{:+.1} dB", layer.volume_db)),
        layer.mute.then(|| "Mute".into()),
        layer.solo.then(|| "Solo".into()),
    ]
    .into_iter()
    .flatten()
    .collect();
    if details.is_empty() {
        name.into()
    } else {
        format!("{name} ({})", details.join(", "))
    }
}

#[cfg(test)]
mod kit_tests {
    use super::*;
    #[test]
    fn kit_metadata_names_notes_and_defaults_are_readable() {
        let settings = instrument_layers::Settings {
            kit: Some(crate::drum_kit::Kit {
                layer: 1,
                rows: None,
                muted: vec![],
                swing: Default::default(),
                notes: vec![crate::drum_kit::Note {
                    note: 127,
                    name: "Source note".into(),
                    velocity: 64,
                }],
            }),
            ..Default::default()
        };
        let text = references(&serde_json::to_vec(&settings).unwrap(), true);
        assert!(text.contains("Drum kit layer 1: 127 Source note / Velocity 64"));
    }
}
