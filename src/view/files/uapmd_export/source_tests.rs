use super::tests::{contents, set_test_instruments};
use super::*;
use cat_smf_editor::{edit::lyric::LYRIC, score::scene, voicevox};
use sha2::{Digest, Sha256};

const SOURCE: &str = "extensions/org.cat2151.cat-smf-editor.source/";

/// Two patterns, one Scene, a Song placing the Scene and a pattern, and a
/// singer track with lyrics.
fn song_with_singer() -> App {
    let (mut app, ..) = crate::view::patterns::workspace_tests::verification_song();
    let event = |tick, status, meta_type, data: &[u8]| Event {
        tick,
        delta: 0,
        status,
        meta_type,
        data: data.to_vec(),
    };
    app.edit_tracks(|music| {
        let mut track = finish(
            vec![
                event(0, 0xff, 0x03, b"Vocal"),
                event(0, 0xff, LYRIC, "ず".as_bytes()),
                event(0, 0x90, 0, &[60, 100]),
                event(480, 0x80, 0, &[60, 0]),
                event(480, 0xff, LYRIC, "ん".as_bytes()),
                event(480, 0x90, 0, &[62, 100]),
                event(960, 0x80, 0, &[62, 0]),
            ],
            960,
        )?;
        voicevox::make_singer(&mut track)?;
        music.tracks.push(track);
        Ok(())
    })
    .unwrap();
    let music = &app.loaded.as_ref().unwrap().music;
    let collection = scene::read(music).unwrap();
    assert_eq!((collection.scenes.len(), collection.song.len()), (1, 2));
    assert_eq!(
        music
            .tracks
            .iter()
            .filter(|t| voicevox::is_singer(t))
            .count(),
        1
    );
    app
}

/// Reads the track clips back from the archive as a reader would, with the
/// hash's text form spelled out here independently of `export`.
fn recomputed_clips_sha256(archive: &[u8]) -> String {
    let stage = tempfile::tempdir().unwrap();
    zip::ZipArchive::new(std::io::Cursor::new(archive))
        .unwrap()
        .extract(stage.path())
        .unwrap();
    let project: serde_json::Value =
        serde_json::from_slice(&std::fs::read(stage.path().join("project.uapmd")).unwrap())
            .unwrap();
    let mut text = String::new();
    let mut notes = 0;
    for (track, item) in project["tracks"].as_array().unwrap().iter().enumerate() {
        for clip in item["clips"].as_array().unwrap() {
            let file = stage.path().join(clip["file"].as_str().unwrap());
            let (resolution, events) = export::clip_events(&file).unwrap();
            text += &format!(
                "clip {track} {} {resolution}\n",
                clip["position_samples"].as_i64().unwrap()
            );
            for event in events {
                let metadata_text = event[1] >> 28 == 0xd && (event[1] >> 8) & 0xff == 1;
                if !metadata_text {
                    notes += usize::from(event[1] >> 28 == 4);
                    text += &event[0].to_string();
                    for word in &event[1..] {
                        text += &format!(" {word:08x}");
                    }
                    text += "\n";
                }
            }
        }
    }
    assert!(notes > 0, "{text}");
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn editing_smf_and_clip_hash_travel_in_the_archive() {
    let _library = unsafe { libloading::Library::new(env!("UAPMD_SHIM_DLL")).unwrap() };
    let mut app = song_with_singer();
    set_test_instruments(&mut app);
    let archive = bytes(&app).unwrap();
    let expected = cat_smf_editor::smf_io::encode(&app.loaded.as_ref().unwrap().music).unwrap();
    assert_eq!(
        contents(archive.clone(), &format!("{SOURCE}source.mid")),
        expected
    );
    let meta: serde_json::Value =
        serde_json::from_slice(&contents(archive.clone(), &format!("{SOURCE}source.json")))
            .unwrap();
    assert_eq!(meta["version"], 1);
    // The patterns' container is SMF track 1; the singer track is not in the Song.
    assert_eq!(meta["tracks"], serde_json::json!([1]));
    assert_eq!(meta["singers"], serde_json::json!([]));
    assert_eq!(
        meta["clips_sha256"].as_str().unwrap(),
        recomputed_clips_sha256(&archive)
    );
}

fn singing_song() -> App {
    use cat_smf_editor::score::{pattern, scene::arrangement};
    let mut app = crate::view::tests::app(cat_smf_editor::edit::tracks::new_song());
    app.edit_tracks(|music| {
        let track = pattern::operations::create_source(music)?;
        let pattern = pattern::operations::create(music, track, None)?;
        let start = pattern::Catalog::read(music)?.patterns[&pattern].tick;
        let container = &mut music.tracks[track];
        voicevox::make_singer(container)?;
        for (offset, status, meta_type, data) in [
            (0, 0xff, LYRIC, "ず".as_bytes()),
            (0, 0x90, 0, &[60, 100]),
            (480, 0x80, 0, &[60, 0]),
            (480, 0xff, LYRIC, "ん".as_bytes()),
            (480, 0x90, 0, &[62, 100]),
            (960, 0x80, 0, &[62, 0]),
        ] {
            cat_smf_editor::edit::insert(
                container,
                Event {
                    tick: start + offset,
                    delta: 0,
                    status,
                    meta_type,
                    data: data.to_vec(),
                },
            );
        }
        cat_smf_editor::edit::refresh_deltas(container)?;
        let lane = arrangement::add_lane(music, None)?;
        for measure in [1, 3] {
            arrangement::place(
                music,
                None,
                lane,
                measure,
                Some(arrangement::PatternOrScene::Pattern(pattern)),
            )?;
        }
        Ok(())
    })
    .unwrap();
    app
}

#[test]
fn singing_container_exports_its_song_score_and_mutes_the_instrument() {
    let _library = unsafe { libloading::Library::new(env!("UAPMD_SHIM_DLL")).unwrap() };
    let mut app = singing_song();
    set_test_instruments(&mut app);
    let archive = bytes(&app).unwrap();
    let meta: serde_json::Value =
        serde_json::from_slice(&contents(archive.clone(), &format!("{SOURCE}source.json")))
            .unwrap();
    assert_eq!(meta["tracks"], serde_json::json!([1]));
    let singers = meta["singers"].as_array().unwrap();
    let [singer] = singers.as_slice() else {
        panic!("expected one singing container: {singers:?}");
    };
    assert_eq!(singer["track"], 1);
    assert_eq!(singer["character"], "ずんだもん");
    assert_eq!(singer["style"], "ノーマル");
    let notes = singer["notes"].as_array().unwrap();
    let sung: Vec<_> = notes
        .iter()
        .filter(|note| !note["key"].is_null())
        .map(|note| {
            (
                note["key"].as_u64().unwrap(),
                note["lyric"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(sung, [(60, "ず"), (62, "ん"), (60, "ず"), (62, "ん")]);
    for note in [notes.first().unwrap(), notes.last().unwrap()] {
        assert!(note["key"].is_null());
        assert_eq!(note["frame_length"], 15);
    }
    let graph: serde_json::Value =
        serde_json::from_slice(&contents(archive, "graphs/0.json")).unwrap();
    let nodes = graph["nodes"].as_array().unwrap();
    let gain = nodes
        .iter()
        .find(|node| node["node_id"] == "layer:0:gain")
        .unwrap();
    assert_eq!(gain["parameters"]["gain"].as_f64(), Some(0.0));
}

/// Writes the repl fixture with the machine's default instrument, so the
/// archive loads where that plugin is installed.
#[test]
#[ignore = "requires CAT_SMF_EDITOR_SOURCE_FIXTURE; writes the repl fixture there"]
fn source_fixture_for_repl() {
    let _library = unsafe { libloading::Library::new(env!("UAPMD_SHIM_DLL")).unwrap() };
    let path = std::path::PathBuf::from(std::env::var_os("CAT_SMF_EDITOR_SOURCE_FIXTURE").unwrap());
    export::write(&path, &bytes(&song_with_singer()).unwrap()).unwrap();
}

#[test]
#[ignore = "requires CAT_SMF_EDITOR_SINGING_FIXTURE; writes the repl fixture there"]
fn singing_fixture_for_repl() {
    let _library = unsafe { libloading::Library::new(env!("UAPMD_SHIM_DLL")).unwrap() };
    let path =
        std::path::PathBuf::from(std::env::var_os("CAT_SMF_EDITOR_SINGING_FIXTURE").unwrap());
    export::write(&path, &bytes(&singing_song()).unwrap()).unwrap();
}
