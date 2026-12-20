use super::*;
use phrase::Looper;

fn press(a: &mut App, ctx: &egui::Context, k: Key, m: Modifiers) {
    frame(a, ctx, vec![key(k, true, m), key(k, false, m)], true);
}
fn pad(a: &mut App, ctx: &egui::Context, k: Key, pressed: bool) {
    frame(a, ctx, vec![key(k, pressed, Modifiers::NONE)], true);
}

/// Notes of pattern `id` as (start, end, pitch) from its start.
fn notes(a: &App, id: u64) -> Vec<(u64, u64, u8)> {
    use cat_smf_editor::score::{
        note_view::{note_off, note_on},
        pattern::{Catalog, body},
    };
    let m = &a.loaded.as_ref().unwrap().music;
    let p = Catalog::read(m).unwrap().patterns[&id].clone();
    let events = body::extract(&m.tracks[p.track].events, p.range().unwrap()).unwrap();
    events
        .iter()
        .filter(|e| note_on(e))
        .map(|e| {
            let off = events
                .iter()
                .find(|o| note_off(o) && o.data[0] == e.data[0] && o.tick > e.tick)
                .unwrap();
            (e.tick - p.tick, off.tick - p.tick, e.data[0])
        })
        .collect()
}

#[test]
fn ctrl_q_quantizes_the_phrase_loop_it_repeats() {
    let mut a = app();
    let ctx = egui::Context::default();
    open_key(&mut a, &ctx);
    press(&mut a, &ctx, Key::Q, Modifiers::CTRL);
    assert!(recorder(&a).settings().quantize);
    press(&mut a, &ctx, Key::E, Modifiers::CTRL);
    let sixteenth = Duration::from_micros(u64::from(recorder(&a).settings().tempo) / 4);
    pad(&mut a, &ctx, Key::Z, true);
    let Looper::Capturing { origin, .. } = session(&a).sound().looper else {
        panic!("{:?}", session(&a).sound().looper)
    };
    // Each key is placed from the first one, so the time the frames take does not add up.
    let at = |a: &mut App, tenths: u32| {
        a.patterns.recording.session.as_mut().unwrap().clock =
            Instant::now() - origin - sixteenth * tenths / 10;
    };
    at(&mut a, 3);
    pad(&mut a, &ctx, Key::Z, false);
    at(&mut a, 9);
    pad(&mut a, &ctx, Key::X, true);
    at(&mut a, 16);
    pad(&mut a, &ctx, Key::X, false);
    at(&mut a, 176);
    frame(&mut a, &ctx, vec![], true);
    let Looper::Looping { pattern, .. } = session(&a).sound().looper else {
        panic!("{:?}", session(&a).sound().looper)
    };
    let grid = u64::from(a.loaded.as_ref().unwrap().music.division) / 4;
    assert_eq!(
        notes(&a, pattern),
        vec![(0, grid, 60), (grid, grid * 2, 62)]
    );
}
