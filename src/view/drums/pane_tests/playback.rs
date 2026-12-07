use super::*;
use crate::play::playback::Mode;

#[test]
fn space_replays_the_last_mode_without_editing_steps() {
    for kind in KINDS {
        for place in [Place::Floating, Place::Dock, Place::Root] {
            let mut a = placed(kind, place);
            let c = context();
            let id = host(place);
            frame(&mut a, &c, ROOT, vec![]);
            let before = song(&a, kind);
            a.playback.last = Mode::Measure;
            for loop_enabled in [false, true] {
                if loop_enabled {
                    press(&mut a, &c, id, Key::R);
                    assert!(a.playback.repeat.is_some());
                }
                press(&mut a, &c, id, Key::Space);
                let pending = a.playback.pending.as_ref().expect("Space starts playback");
                assert_eq!(pending.active.mode, Mode::Measure);
                assert!(a.playback.repeat.is_none());
                assert!(!a.drum_editor.loop_enabled);
                assert_eq!(song(&a, kind), before);
                key(&mut a, &c, id, Key::Space, Modifiers::SHIFT);
                assert!(a.playback.pending.is_none());
            }
        }
    }
}
