//! The keyboard reopened at startup beside the Song window, with the focus where the app closed.
use super::*;
use crate::view::recording::{close_for_exit, resume, window};

/// Starts the app with the keyboard to resume and the Song window on the screen.
fn start(keyboard_focused: bool) -> (App, egui::Context) {
    let (mut a, c, _, _, _) = verification_song();
    a.config.phrase_loop = true;
    a.config.keyboard_focused = keyboard_focused;
    resume(&mut a);
    c.data_mut(|d| {
        d.insert_temp(
            egui::Id::unique(("window-geometry", Pane::Song.viewport())),
            [460.0_f32, 520.0, 760.0, 520.0],
        )
    });
    (a, c)
}
fn focus_sent(c: &egui::Context, id: egui::ViewportId) -> bool {
    c.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique(("workspace-focus", id))))
        .unwrap_or(false)
}

#[test]
fn a_resumed_keyboard_that_had_the_focus_at_exit_keeps_it() {
    let (mut a, c) = start(true);
    // Building the song asked for the focus; the resumed app has not yet.
    focus_sent(&c, Pane::Song.viewport());
    focus_sent(&c, egui::ViewportId::ROOT);
    focus(&c, egui::ViewportId::ROOT);
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
    // The new keyboard window has the focus; no other window asks for it.
    focus(&c, window::viewport());
    for _ in 0..5 {
        frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    }
    assert!(!focus_sent(&c, Pane::Song.viewport()));
    assert!(!focus_sent(&c, egui::ViewportId::ROOT));
    assert!(close_for_exit(&mut a));
    assert!(a.config.keyboard_focused);
}

#[test]
fn the_resumed_keyboard_opens_after_the_first_frame_of_the_main_window() {
    for keyboard_focused in [true, false] {
        let (mut a, _) = start(keyboard_focused);
        // A fresh context starts at the main window's first frame, as the app does.
        let c = context();
        c.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique(("window-geometry", Pane::Song.viewport())),
                [460.0_f32, 520.0, 760.0, 520.0],
            )
        });
        // The main window appears and takes the front only at the end of its first frame.
        frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
        assert!(!a.patterns.recording.is_open());
        for _ in 0..3 {
            frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
        }
        assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
    }
}

#[test]
fn the_song_window_gets_the_focus_back_when_it_had_it_at_exit() {
    for phrase_loop in [true, false] {
        let (mut a, c) = start(false);
        a.config.phrase_loop = phrase_loop;
        resume(&mut a);
        focus_sent(&c, Pane::Song.viewport());
        focus(&c, egui::ViewportId::ROOT);
        frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
        assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
        assert!(focus_sent(&c, Pane::Song.viewport()), "{phrase_loop}");
    }
}

#[test]
fn the_app_closes_remembering_whether_the_keyboard_had_the_focus_last() {
    let (mut a, c) = start(false);
    focus(&c, Pane::Song.viewport());
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
    focus(&c, window::viewport());
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    // Clicking the editor's close button focuses the editor before the close.
    focus(&c, egui::ViewportId::ROOT);
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(close_for_exit(&mut a));
    assert!(a.config.keyboard_focused);

    let (mut a, c) = start(true);
    focus(&c, Pane::Song.viewport());
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
    focus(&c, Pane::Song.viewport());
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    focus(&c, egui::ViewportId::ROOT);
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(close_for_exit(&mut a));
    assert!(!a.config.keyboard_focused);
}

#[test]
fn the_keyboard_stays_closed_while_the_exit_confirmation_waits() {
    let (mut a, c) = start(false);
    a.config.phrase_loop = false;
    resume(&mut a);
    focus(&c, Pane::Song.viewport());
    frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
    crate::play::mixer::volume::set(&mut a, 0, 0.5).unwrap();
    let mut close = egui::RawInput::default();
    close
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    let _ = crate::egui_frame::headless(c.run_ui(close, |ui| {
        let ctx = &ui.ctx().clone();
        crate::view::show(&mut a, ui);
        a.close(ctx);
    }));
    assert!(a.config.navigation.departure.is_some());
    // A reopened keyboard would take the focus and the keys that answer the confirmation.
    for _ in 0..3 {
        frame(&mut a, &c, egui::ViewportId::ROOT, vec![]);
    }
    assert!(!a.patterns.recording.is_open());
}
