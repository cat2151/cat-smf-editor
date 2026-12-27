//! Every view alone in a dock window, and the windows the panes open, are drawn in English,
//! tooltips included.
use super::every_view::{kind, placing, showing};
use super::*;
use crate::view::patterns::workspace::Pane;
use cat_smf_editor::i18n::{contains_japanese, t};

/// The text of every window last drawn in `c`.
fn texts(c: &egui::Context) -> Vec<String> {
    let mut ids = c
        .data(|d| d.get_temp::<Vec<egui::ViewportId>>(egui::Id::unique("workspace-outputs")))
        .unwrap_or_default();
    ids.insert(0, ROOT);
    ids.dedup();
    ids.into_iter()
        .flat_map(|id| {
            c.data(|d| {
                d.get_temp::<Vec<egui::epaint::ClippedShape>>(egui::Id::unique((
                    "workspace-shapes",
                    id,
                )))
            })
            .unwrap_or_default()
        })
        .filter_map(|s| match s.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// The texts of `a`'s windows, and then of the same windows with every tooltip shown. With every
/// tooltip shown, the keyboard's companion windows draw nothing, so both are kept. A new area and
/// each of its tooltips are sized invisibly on their first passes.
fn drawn(a: &mut App, c: &egui::Context) -> Vec<String> {
    let mut out = vec![];
    for everything in [false, true] {
        c.memory_mut(|m| m.set_everything_is_visible(everything));
        for _ in 0..3 {
            frame(a, c, ROOT, vec![]);
        }
        out.extend(texts(c));
    }
    out
}

/// Each of `keys` is in some drawn text, and nothing drawn has Japanese.
fn assert_english(name: &str, texts: &[String], keys: &[&str]) {
    let missing: Vec<_> = keys
        .iter()
        .filter(|key| !texts.iter().any(|text| text.contains(t(key))))
        .collect();
    assert!(missing.is_empty(), "{name}: not drawn {missing:?}");
    let japanese: Vec<_> = texts
        .iter()
        .filter(|text| contains_japanese(text))
        .collect();
    assert!(japanese.is_empty(), "{name}: {japanese:?}");
}

#[test]
fn every_view_alone_in_a_dock_window_is_english() {
    for name in crate::store::layout::tests::view_names() {
        let view = kind(&name);
        if view == ViewKind::EventList {
            continue;
        }
        let (mut a, c) = showing(view);
        a.layout.spec = placing(&name).unwrap();
        frame(&mut a, &c, ROOT, vec![]);
        if matches!(view, ViewKind::Keyboard | ViewKind::Piano) {
            key(&mut a, &c, Pane::Song.viewport(), Key::R, Modifiers::SHIFT);
            assert!(a.patterns.recording.is_open(), "{:?}", a.load_error);
        }
        let texts = drawn(&mut a, &c);
        assert!(!texts.is_empty(), "{name}");
        assert_english(&name, &texts, &[]);
    }
}

#[test]
fn the_windows_the_panes_open_are_english() {
    use crate::view::palette::tests::windows::fixture;
    let cases: [(Screen, &[&str]); 10] = [
        (Screen::Overview, &[]),
        (Screen::Timeline, &[]),
        (Screen::Mixer, &[]),
        (Screen::Browser, &[]),
        (Screen::Analysis, &[]),
        (Screen::Patterns, &[]),
        (Screen::Scene, &[]),
        (Screen::Song, &[]),
        (Screen::ArrangementInput, &[]),
        (
            Screen::Recording,
            &[
                "recording_range",
                "recording_measures",
                "recording_clear_history",
                "recording_all_containers",
                "recording_loop_to_song",
            ],
        ),
    ];
    for (screen, keys) in cases {
        let (mut a, c, _) = fixture(screen).unwrap();
        if screen == Screen::Recording {
            // A loop range shows its length, too.
            let settings = crate::view::recording::settings_viewport();
            key(&mut a, &c, settings, Key::R, Modifiers::CTRL);
        }
        let texts = drawn(&mut a, &c);
        assert_english(&format!("{screen:?}"), &texts, keys);
    }
}
