//! What stays in memory once an instrument is replaced. Never connects a cpal output stream.
use super::*;
use cat_smf_editor::{
    chain_settings::PluginState,
    host::PluginKey,
    patch_reference::{PatchReference, Source},
    patch_roots::Table,
    score::layer_track::ResolvedLayer,
};
use std::path::{Path, PathBuf};

const RATE: u32 = 48000;

/// The factory patch `inside` the binary of the installed plugin `id`, and that binary.
fn built_in(table: &Table, player: &Path, id: &str, inside: &str) -> (Patch, PathBuf) {
    let installed = table.plugins.iter().find(|p| p.id == id).expect(id);
    let bundle = PathBuf::from(&installed.bundle_path);
    let plugin = PluginKey {
        format: installed.format.clone(),
        id: id.into(),
        name: id.into(),
        vendor: String::new(),
        bundle_path: installed.bundle_path.clone(),
    };
    let reference = PatchReference {
        plugin: plugin.clone(),
        source: Source::Catalog {
            path: bundle.join(inside),
            file: bundle.clone(),
        },
        display: inside.into(),
    };
    let state = crate::player::state_request::generate(&reference, Some(player.into())).unwrap();
    let patch = Patch {
        layers: vec![ResolvedLayer {
            settings: Default::default(),
            instrument: Some(PluginState {
                reference: Some(reference),
                plugin,
                state,
                preset_name: None,
                bypass: false,
            }),
        }],
        ..Default::default()
    };
    (patch, bundle)
}

/// The peak of one second with a held note.
fn peak(native: &Native) -> f32 {
    let mut render = unsafe { native.render() };
    let mut velocities = [0; 128];
    velocities[64] = 100;
    let mut durations = [0; 128];
    durations[64] = u64::MAX;
    let mut audio = [0.0; 2048];
    let mut heard = 0.0f32;
    for block in 0..RATE / 1024 {
        let changed = i32::from(block == 0);
        assert!(render.process(&velocities, &durations, changed, &mut audio, 2));
        heard = audio.iter().fold(heard, |peak, s| peak.max(s.abs()));
        native.pump();
    }
    heard
}

fn loaded(bundle: &Path) -> bool {
    libloading::os::windows::Library::open_already_loaded(bundle).is_ok()
}

#[test]
#[ignore = "requires Altitude, Niner and the sibling release player; offline only"]
fn replacing_niner_keeps_the_process_alive_and_only_niner_loaded() {
    let work = tempfile::tempdir().unwrap();
    let _library = cat_smf_editor::native_library::load_at(work.path()).unwrap();
    let player = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cat-plugin-player/target/release/cat-plugin-player.exe");
    let output = crate::player::state_request::headless(Some(player.clone()), "--patch-roots")
        .unwrap()
        .output()
        .unwrap();
    let table: Table = serde_json::from_slice(&output.stdout).unwrap();
    let (niner, niner_bundle) = built_in(&table, &player, "com.hyperfocusdsp.niner", "808.niner");
    let (altitude, altitude_bundle) = built_in(
        &table,
        &player,
        "nakst.Altitude",
        "patches/Factory Basses/BA Assassin.synthpatch",
    );

    let native = Native::open(RATE, &niner).unwrap();
    let niner_peak = peak(&native);
    let native = native.reload(RATE, &altitude).unwrap();
    // A thread Niner left behind runs into its unloaded code within this time.
    std::thread::sleep(std::time::Duration::from_secs(2));
    let altitude_peak = peak(&native);
    println!("Niner peak {niner_peak}, then Altitude peak {altitude_peak}");
    assert!(
        niner_peak > 0.01 && altitude_peak > 0.01,
        "a patch stayed silent"
    );
    assert!(loaded(&altitude_bundle), "Altitude plays from its module");

    drop(native);
    assert!(loaded(&niner_bundle), "Niner was unloaded");
    assert!(!loaded(&altitude_bundle), "Altitude stayed loaded");
}
