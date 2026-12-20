use super::app;
use cat_smf_editor::model::{Event, Music, Track};
use eframe::egui;

#[test]
fn mbt_color_marks_beat_first_row_its_tick_and_later_rows() {
    let events = [0, 0, 10, 490, 490, 500, 960, 1440, 1920]
        .into_iter()
        .map(|tick| Event {
            delta: 0,
            tick,
            status: 0x90,
            meta_type: 0,
            data: vec![60, 100],
        })
        .collect();
    let mut app = app(Music {
        format: 1,
        division: 480,
        tracks: vec![Track { events }],
    });
    app.note_mode = false;
    app.cursor_row = Some(4);
    let ctx = egui::Context::default();
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1800.0, 900.0),
        )),
        ..Default::default()
    };
    let _ = crate::egui_frame::headless(ctx.run_ui(input(), |ui| crate::view::show(&mut app, ui)));
    let output =
        crate::egui_frame::headless(ctx.run_ui(input(), |ui| crate::view::show(&mut app, ui)));
    let colors = |label: &str| {
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == label => Some(
                    text.galley
                        .job
                        .sections
                        .iter()
                        .map(|s| s.format.color)
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let rgb = egui::Color32::from_rgb;
    let normal = ctx.global_style().visuals.text_color();
    // Measure, beat, tick; only the beat is colored. egui merges equal neighbouring sections,
    // so read the color at each part's first byte rather than counting sections.
    let beat = |label: &str| {
        let beat_at = label.find(':').unwrap() + 1;
        output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == label => {
                    Some(&text.galley.job)
                }
                _ => None,
            })
            .map(|job| {
                let at = |byte: usize| {
                    job.sections
                        .iter()
                        .find(|s| (s.byte_range.start.0..s.byte_range.end.0).contains(&byte))
                        .unwrap()
                        .format
                        .color
                };
                assert_eq!((at(0), at(label.len() - 1)), (normal, normal));
                at(beat_at)
            })
            .collect::<Vec<_>>()
    };
    let (cyan, pink) = (rgb(0x66, 0xd9, 0xef), rgb(0xf9, 0x26, 0x72));
    // Beat's first row, the rest of its tick dimmed, later ticks in normal text.
    assert_eq!(beat("1:1: 0"), [cyan, rgb(0x38, 0x77, 0x83)]);
    assert_eq!(beat("1:1:10"), [normal]);
    // The first row need not sit on the beat; the selected row keeps its MBT color.
    assert_eq!(colors(" 490")[1], [egui::Color32::LIGHT_BLUE]);
    assert_eq!(beat("1:2:10"), [pink, rgb(0x88, 0x14, 0x3e)]);
    assert_eq!(beat("1:2:20"), [normal]);
    assert_eq!(beat("1:3: 0"), [rgb(0xfd, 0x97, 0x1f)]);
    assert_eq!(beat("1:4: 0"), [rgb(0xa6, 0xe2, 0x2e)]);
    assert_eq!(beat("2:1: 0"), [cyan]);
}
