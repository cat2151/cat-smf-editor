use super::*;
use cat_smf_editor::native_library::{shim_hash, SHIM_NAME};
use std::{fs, path::Path};

fn write_shim(cache: &Path, hash: &str) -> PathBuf {
    let directory = cache.join("native").join(hash);
    fs::create_dir_all(&directory).unwrap();
    let dll = directory.join(SHIM_NAME);
    fs::write(&dll, b"cache fixture").unwrap();
    dll
}

fn frame(app: &mut crate::app::App, ctx: &egui::Context, events: Vec<egui::Event>) {
    let _ = crate::egui_frame::headless(ctx.run_pass(
        egui::RawInput {
            events,
            ..Default::default()
        },
        |ctx| {
            app.lifecycle.observe_input(ctx);
            app.frame_started(ctx);
            app.frame_completed(ctx, true);
        },
    ));
}

#[test]
fn one_sweep_runs_only_after_delivered_idle_and_quiet_input() {
    let cache = tempfile::tempdir().unwrap();
    let current = shim_hash();
    let old_hash = if current == "0000000000000000" {
        "0000000000000001"
    } else {
        "0000000000000000"
    };
    let current_dll = write_shim(cache.path(), &current);
    let old_dll = write_shim(cache.path(), old_hash);
    let ctx = egui::Context::default();
    let mut app = crate::view::tests::app(cat_smf_editor::edit::tracks::new_song());
    app.lifecycle
        .enable_native_cache_cleanup(cache.path().to_owned());

    app.startup.pending = true;
    frame(&mut app, &ctx, vec![]);
    assert!(app.lifecycle.native_cache.idle_since.is_none());

    app.startup.pending = false;
    frame(&mut app, &ctx, vec![]);
    assert!(app.lifecycle.native_cache.idle_since.is_none());
    frame(&mut app, &ctx, vec![]);
    assert!(app.lifecycle.native_cache.idle_since.is_some());
    assert!(app.lifecycle.native_cache.worker.is_none());

    app.lifecycle.native_cache.idle_since = Some(Instant::now() - IDLE_DELAY);
    frame(
        &mut app,
        &ctx,
        vec![egui::Event::PointerMoved(egui::pos2(10.0, 10.0))],
    );
    assert!(app.lifecycle.native_cache.idle_since.is_none());
    assert!(app.lifecycle.native_cache.worker.is_none());
    assert!(old_dll.is_file());

    frame(&mut app, &ctx, vec![]);
    app.lifecycle.native_cache.idle_since = Some(Instant::now() - IDLE_DELAY);
    frame(&mut app, &ctx, vec![]);
    let Worker {
        activity, thread, ..
    } = app.lifecycle.native_cache.worker.take().unwrap();
    thread.join().unwrap();
    drop(activity);
    assert!(!old_dll.parent().unwrap().exists());
    assert!(current_dll.is_file());

    let later = write_shim(cache.path(), old_hash);
    frame(&mut app, &ctx, vec![]);
    assert!(app.lifecycle.native_cache.worker.is_none());
    assert!(later.is_file());
}
