//! Patches inside the plugin binary: chosen, saved, reopened and rendered offline.
use super::*;
use cat_smf_editor::patch_reference::{PatchReference, Source};

/// Plugin ID and one factory patch, as its place inside the plugin.
const PATCHES: [(&str, &str); 3] = [
    (
        "nakst.Altitude",
        "patches/Factory Basses/BA Assassin.synthpatch",
    ),
    (
        "nakst.Apricot",
        "patches/Factory Arps/AR Dirty Square FD.synthpatch",
    ),
    ("com.hyperfocusdsp.niner", "808.niner"),
];

#[test]
#[ignore = "requires Altitude, Apricot, Niner and the sibling release player; offline only"]
fn built_in_patches_are_chosen_saved_reopened_and_heard() {
    let work = tempfile::tempdir().unwrap();
    let _library = cat_smf_editor::native_library::load_at(work.path()).unwrap();
    let player = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cat-plugin-player/target/release/cat-plugin-player.exe");
    let output = crate::player::state_request::headless(Some(player.clone()), "--patch-roots")
        .unwrap()
        .output()
        .unwrap();
    let table: cat_smf_editor::patch_roots::Table = serde_json::from_slice(&output.stdout).unwrap();
    let _roots = crate::player::patch_roots::Assumed::with_table(table.clone());
    for (id, inside) in PATCHES {
        let installed = table.plugins.iter().find(|p| p.id == id).expect(id);
        let bundle = PathBuf::from(&installed.bundle_path);
        let offered = PatchReference {
            plugin: PluginKey {
                format: installed.format.clone(),
                id: id.into(),
                name: id.into(),
                vendor: String::new(),
                bundle_path: installed.bundle_path.clone(),
            },
            source: Source::Catalog {
                path: bundle.join(inside),
                file: bundle,
            },
            display: inside.into(),
        };
        let state = crate::player::state_request::generate(&offered, Some(player.clone())).unwrap();

        let file = work.path().join(format!("{id}.mid"));
        std::fs::write(&file, cat_smf_editor::smf_io::encode(&music()).unwrap()).unwrap();
        let open_song = || {
            let mut app = crate::view::tests::app(music());
            app.player_selection.executable = Some(player.clone());
            app.saved.directory = Some(work.path().into());
            app.load_mid_unchecked(file.clone());
            assert!(app.load_error.is_none(), "{:?}", app.load_error);
            app
        };
        let mut app = open_song();
        app.select_track(1);
        let target = Target {
            open: Open::Patch { track: 1 },
            bulk: false,
            original: app.loaded.as_ref().unwrap().original.clone(),
        };
        let slot = PluginState {
            reference: Some(offered.clone()),
            plugin: offered.plugin.clone(),
            state: state.clone(),
            preset_name: Some(inside.into()),
            bypass: false,
        };
        select(&mut app, target.open, Some(&target), slot).unwrap();
        let chosen = app.loaded.as_ref().unwrap().patches[1].layers[0]
            .instrument
            .clone()
            .unwrap();
        assert_eq!(chosen.reference.as_ref(), Some(&offered));
        assert!(chosen.state == state, "{id}: another state");
        app.saved.save_confirmed().unwrap();
        drop(app);

        // The state cache of this app is empty, so the saved reference alone restores the patch.
        let reopened = open_song();
        let restored = reopened.loaded.as_ref().unwrap().patches[1].layers[0]
            .instrument
            .clone()
            .unwrap();
        assert_eq!(restored.reference.as_ref(), Some(&offered));
        println!(
            "{id}: state of {} bytes, restored alike: {}",
            state.len(),
            restored.state == state
        );
        drop(reopened);

        let wav = work.path().join(format!("{id}.wav"));
        crate::play::render_wav::run(crate::store::cli::Render {
            player: Some(player.clone()),
            mid: file,
            wav: wav.clone(),
            track: Some(1),
        })
        .unwrap();
        // 16-bit samples after the 44-byte header.
        let peak = std::fs::read(&wav).unwrap()[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|s| i16::from_le_bytes(*s).unsigned_abs())
            .max()
            .unwrap();
        println!("{id}: {inside} peak {peak}");
        assert!(peak > 327, "{id} stayed silent");
    }
}
