//! Portable UAPMD performance archive; editor metadata stays in the SMF document.
use crate::{
    chain_settings::PluginState,
    host::PluginKey,
    model::{Music, Track},
    patch_roots::Roots,
};
use std::{
    ffi::{c_char, CStr, CString},
    io::{Cursor, Write},
    path::Path,
};

unsafe extern "C" {
    fn smfe_write_project(directory: *const c_char, manifest: *const c_char) -> *const c_char;
    fn smfe_clip_events(path: *const c_char) -> *const c_char;
}

pub struct Part {
    /// Index of the editing SMF track this part plays.
    pub source_track: usize,
    pub layers: Vec<Layer>,
    pub effects: Vec<PluginState>,
    pub volume: f64,
}

pub struct Layer {
    pub track: Track,
    pub plugin: PluginKey,
    pub state: Option<PluginState>,
    pub volume: f64,
    pub muted: bool,
}

#[derive(serde::Serialize)]
pub struct Singer {
    pub track: usize,
    pub character: String,
    pub style: String,
    pub notes: Vec<crate::voicevox::score::ScoreNote>,
}

mod graph;

/// The editing SMF travels with the performance so another host can restore
/// patterns, scenes, the Song and singers from its meta events.
pub const SOURCE_EXTENSION: &str = "extensions/org.cat2151.cat-smf-editor.source/";

/// One MIDI clip of a project track, as UAPMD holds it after loading the clip.
pub struct ClipEvents {
    pub track: usize,
    pub position_samples: i64,
    pub tick_resolution: u32,
    /// `[tick, word...]` per UMP message.
    pub events: Vec<Vec<u64>>,
}

/// Reads a clip file (`.mid` or `.midi2`) with UAPMD's own reader.
pub fn clip_events(path: &Path) -> Result<(u32, Vec<Vec<u64>>), String> {
    let name =
        CString::new(path.to_str().ok_or("Clip path is not UTF-8")?).map_err(|e| e.to_string())?;
    // The DLL owns the thread-local response until the next call; copy it immediately.
    let response = unsafe {
        let ptr = smfe_clip_events(name.as_ptr());
        if ptr.is_null() {
            return Err("Clip reader returned no data".into());
        }
        CStr::from_ptr(ptr).to_bytes().to_vec()
    };
    let value: serde_json::Value = serde_json::from_slice(&response).map_err(|e| e.to_string())?;
    if let Some(error) = value["error"].as_str() {
        return Err(error.into());
    }
    let resolution = value["tick_resolution"]
        .as_u64()
        .ok_or("Missing tick resolution")?;
    let events = serde_json::from_value(value["events"].clone()).map_err(|e| e.to_string())?;
    Ok((resolution as u32, events))
}

/// Lets a reader detect that the performance clips were edited after export,
/// making the bundled SMF stale. Hashes loaded events rather than `clips/`
/// files, because a host's unedited resave rewrites `.mid` as `.midi2` under
/// new names; the clip name that resave adds as Flex Data metadata text is
/// left out for the same reason. The reader in repl-plugin-player copies
/// this definition.
pub fn clips_sha256(clips: &mut [ClipEvents]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    clips.sort_by_key(|clip| (clip.track, clip.position_samples));
    let mut text = String::new();
    for clip in clips.iter() {
        let _ = writeln!(
            text,
            "clip {} {} {}",
            clip.track, clip.position_samples, clip.tick_resolution
        );
        for event in &clip.events {
            let Some((tick, words)) = event.split_first() else {
                continue;
            };
            let first = words.first().copied().unwrap_or_default();
            if first >> 28 == 0xd && (first >> 8) & 0xff == 1 {
                continue;
            }
            let _ = write!(text, "{tick}");
            for word in words {
                let _ = write!(text, " {word:08x}");
            }
            text.push('\n');
        }
    }
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn archive(
    division: u16,
    master: Track,
    parts: Vec<Part>,
    master_effects: &[PluginState],
    source: &[u8],
    singers: &[Singer],
    roots: &mut dyn Roots,
) -> Result<Vec<u8>, String> {
    let stage = tempfile::tempdir().map_err(|e| e.to_string())?;
    let root = stage.path();
    let mut entries = vec![];
    let mut add = |name: String, bytes: Vec<u8>| -> Result<(), String> {
        let path = root.join(&name);
        std::fs::create_dir_all(path.parent().ok_or("Missing parent")?)
            .map_err(|e| e.to_string())?;
        std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
        entries.push((name, bytes));
        Ok(())
    };
    let smf = |track| {
        crate::smf_io::encode(&Music {
            format: 0,
            division,
            tracks: vec![track],
        })
    };
    add("clips/master.mid".into(), smf(master)?)?;
    let mut tracks = vec![];
    let mut references = vec![];
    let mut grouped_sources = std::collections::HashSet::new();
    let source_tracks: Vec<_> = parts.iter().map(|part| part.source_track).collect();
    for (i, part) in parts.into_iter().enumerate() {
        if part.layers.is_empty() || part.layers.len() > 16 {
            return Err("Project effect graph requires between 1 and 16 instrument layers".into());
        }
        let grouped = part.layers.len() > 1;
        let mut clips = vec![];
        for (layer, data) in part.layers.iter().enumerate() {
            let name = if grouped {
                format!("clips/{i}-{layer}.mid")
            } else {
                format!("clips/{i}.mid")
            };
            add(name.clone(), smf(data.track.clone())?)?;
            if grouped {
                grouped_sources.insert(name.clone());
            }
            clips.push(name);
        }
        let id = format!("cat-smf-editor:track:{}", i + 1);
        let (graph, patches) = graph::track(i, &id, &part, &mut add, roots)?;
        references.extend(patches);
        add(
            format!("graphs/{i}.json"),
            serde_json::to_vec(&graph).map_err(|e| e.to_string())?,
        )?;
        tracks.push(serde_json::json!({"id":id,"volume":part.volume,"clips":clips}));
    }
    if !master_effects.is_empty() {
        let (graph, patches) = graph::master(master_effects, &mut add, roots)?;
        references.extend(patches);
        add(
            "graphs/master.json".into(),
            serde_json::to_vec(&graph).map_err(|e| e.to_string())?,
        )?;
    }
    if !references.is_empty() {
        add(
            "extensions/org.cat2151.cat-smf-editor.patch-references/patches.json".into(),
            serde_json::to_vec(&serde_json::json!({"version":1,"patches":references}))
                .map_err(|e| e.to_string())?,
        )?;
    }
    let manifest =
        CString::new(serde_json::json!({"division":division,"tracks":tracks,"master_effects":!master_effects.is_empty()}).to_string())
            .map_err(|e| e.to_string())?;
    let directory = CString::new(root.to_str().ok_or("Project directory is not UTF-8")?)
        .map_err(|e| e.to_string())?;
    let error = unsafe {
        let ptr = smfe_write_project(directory.as_ptr(), manifest.as_ptr());
        if ptr.is_null() {
            return Err("Project writer returned no response".into());
        }
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    };
    if !error.is_empty() {
        return Err(error);
    }
    for (i, track) in tracks.iter().enumerate() {
        if track["clips"]
            .as_array()
            .is_some_and(|clips| clips.len() > 1)
        {
            let name = format!("clips/{i}.midi2");
            entries.push((
                name.clone(),
                std::fs::read(root.join(name)).map_err(|e| e.to_string())?,
            ));
        }
    }
    entries.push((
        "project.uapmd".into(),
        std::fs::read(root.join("project.uapmd")).map_err(|e| e.to_string())?,
    ));
    entries.retain(|(name, _)| !grouped_sources.contains(name));
    let mut clips = vec![];
    for (i, track) in tracks.iter().enumerate() {
        let file = match track["clips"].as_array().map(Vec::as_slice) {
            Some([single]) => single.as_str().unwrap_or_default().to_string(),
            _ => format!("clips/{i}.midi2"),
        };
        let (tick_resolution, events) = clip_events(&root.join(file))?;
        clips.push(ClipEvents {
            track: i,
            position_samples: 0,
            tick_resolution,
            events,
        });
    }
    let clips = clips_sha256(&mut clips);
    entries.push((format!("{SOURCE_EXTENSION}source.mid"), source.to_vec()));
    entries.push((
        format!("{SOURCE_EXTENSION}source.json"),
        serde_json::to_vec(
            &serde_json::json!({"version":1,"clips_sha256":clips,"tracks":source_tracks,"singers":singers}),
        )
        .map_err(|e| e.to_string())?,
    ));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

/// Replace only after all conversion and archive creation succeeded.
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    file.as_file().sync_all().map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
