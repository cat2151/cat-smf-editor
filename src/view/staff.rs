//! Grand staff of the current track right of the single-column rows, scrolling with time.
use crate::app::App;
use crate::view::piano_roll::{self, minimap};
use crate::view::timeline_follow::Follow;
use crate::view::timeline_repeat as repeat;
use crate::view::timeline_zoom::BUTTON;
use eframe::egui::{self, Color32};
use score::Staff;

mod beam;
mod glyphs;
mod lyrics;
mod mml;
mod notation;
mod score;
mod spacing;
#[cfg(test)]
mod tests;

/// Distance between two staff lines at vertical zoom 1.
const GAP: f32 = 9.0;
/// Room above the staff for text comments.
const COMMENTS: f32 = 34.0;
/// Share of the pitch color in notes that are not sounding on a dark background.
const TINT: f32 = 0.25;
const PAPER: Color32 = Color32::from_rgb(0xfb, 0xf9, 0xf2);
const INK: Color32 = Color32::from_gray(24);

#[derive(Default)]
pub struct State {
    viewport: crate::view::timeline_controls::Viewport,
    repeat_drag: repeat::State,
    light: bool,
    /// Cursor tick last scrolled into view while stopped.
    revealed: Option<u64>,
    mml_track: Option<usize>,
    mml_measure: Option<(u64, u64)>,
}

pub(super) fn suspend(app: &mut App) {
    app.staff.viewport.suspend();
    app.staff.repeat_drag = Default::default();
}

struct Palette {
    paper: Color32,
    ink: Color32,
    /// Staff lines and barlines.
    lines: Color32,
    others: Color32,
    comments: Color32,
}

impl Palette {
    fn new(light: bool, ui: &egui::Ui) -> Self {
        if light {
            Self {
                paper: PAPER,
                ink: INK,
                lines: INK,
                others: Color32::from_gray(200),
                comments: INK,
            }
        } else {
            Self {
                paper: ui.visuals().panel_fill,
                ink: Color32::WHITE,
                lines: Color32::from_gray(150),
                others: Color32::from_gray(70),
                comments: Color32::from_rgb(0xe6, 0xdb, 0x74),
            }
        }
    }

    /// Sounding notes blink in their pitch color; others are ink on paper, or a light gray
    /// faintly tinted with their pitch color.
    fn note(&self, light: bool, color: Color32, lit: bool) -> Color32 {
        if light && !lit {
            self.ink
        } else {
            Self::dark_note(color, lit)
        }
    }

    fn dark_note(color: Color32, lit: bool) -> Color32 {
        if lit {
            color
        } else {
            Self::tinted(color)
        }
    }

    fn tinted(color: Color32) -> Color32 {
        let [r, g, b, _] = color.to_array();
        let tint = |c: u8| (220.0 * (1.0 - TINT) + f32::from(c) * TINT) as u8;
        Color32::from_rgb(tint(r), tint(g), tint(b))
    }
}

pub(crate) fn show(app: &mut App, ui: &mut egui::Ui) {
    let Some(loaded) = &app.loaded else {
        return;
    };
    let track = app.track;
    let cursor = crate::play::playback::location(app).0;
    let playing = crate::play::transport::display_tick_for(app, track);
    let mut following = Follow::new(ui.ctx(), app.playback.follow, playing);
    let sources = crate::play::playback::performance(app);
    let lyrics = crate::view::note_lyrics::read(&loaded.music, track, &sources[track]);
    // One list per track, since beams join notes of one track only.
    let tracks: Vec<_> = sources
        .iter()
        .enumerate()
        .map(|(t, source)| score::notes(loaded, t, source))
        .collect();
    let mut voices = vec![tracks[track].as_slice()];
    let mut others: Vec<_> = (0..loaded.music.tracks.len())
        .filter(|&t| t != track)
        .map(|t| tracks[t].as_slice())
        .collect();
    let mut voiced = vec![track];
    // A track without notes shows the other tracks' notes in pitch colors instead of gray.
    if voices[0].is_empty() {
        voices = std::mem::take(&mut others);
        voiced = (0..loaded.music.tracks.len())
            .filter(|&t| t != track)
            .collect();
    }
    let mut overview = piano_roll::layout_from(loaded, &sources, &voiced, track, cursor);
    let mut layout = piano_roll::layout_from(loaded, &sources, &[track], track, cursor);
    let tempos = minimap::Data::read(loaded, track);
    tempos.extend_timeline(loaded, track, &mut overview);
    tempos.extend_timeline(loaded, track, &mut layout);
    let range = app.playback.repeat;
    let state = &mut app.staff;
    state
        .viewport
        .begin(crate::view::timeline_controls::Screen::Staff);
    state.viewport.panes = 1;
    // Stopping also reveals the cursor, since playback scrolled away from it.
    let reveal = playing.is_none() && state.revealed != Some(cursor);
    state.revealed = playing.is_none().then_some(cursor);
    let palette = Palette::new(state.light, ui);
    let reference = playing.unwrap_or(cursor);
    ui.horizontal(|ui| {
        if let Some(title) = loaded.music.tracks.first().and_then(|t| t.name()) {
            ui.strong(title);
        }
        if let Some(bpm) = tempos.tempo_at(reference) {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 18.0), egui::Sense::hover());
            glyphs::Pen {
                painter: ui.painter(),
                origin: egui::pos2(rect.left() + 1.0, rect.bottom() - 4.0),
                gap: 5.0,
                color: ui.visuals().text_color(),
            }
            .note(0, true);
            ui.label(format!("= {bpm:.0}"));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.toggle_value(&mut state.light, "☀");
        });
    });
    let ppqn = score::ppqn(loaded);
    let measure = mml::measure(loaded, track, reference);
    let beats = mml::beats(loaded, track, measure);
    let mml = mml::rows(&tracks, measure, ppqn, &beats);
    // The area keeps the unzoomed staff's height; vertical zoom scales the staff inside it.
    let steps = tracks.iter().flatten().map(|note| note.spelled.step);
    let mut staff = Staff::from_steps(steps, GAP);
    // The staff's scroll area does not float its scrollbars.
    let bar = egui::style::ScrollStyle {
        floating: false,
        ..ui.spacing().scroll
    }
    .allocated_width();
    let required = |height| {
        crate::view::timeline_zoom::BAR
            + crate::view::timeline_minimap::height_with_content(
                repeat::HEIGHT + COMMENTS + height + GAP + bar,
            )
    };
    let core = required(Staff::from_steps(std::iter::empty(), GAP).height());
    let available = (ui.available_height() - ui.spacing().item_spacing.y).max(0.0);
    let mml_height = mml::height(&mml) + bar;
    let mml_min = mml::height(&mml[..mml.len().min(1)]) + bar;
    // Keep the grand staff at its natural height. Ledger-note overflow scrolls
    // before it takes the room needed by MML; a short window still leaves an MML row.
    let reserved = mml_height
        .min((available - core).max(mml_min))
        .min(available);
    let staff_height = required(staff.height()).min((available - reserved).max(0.0));
    let area = ui
        .allocate_ui_with_layout(
            egui::vec2(ui.available_width(), staff_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| state.viewport.bars(ui, state.repeat_drag.is_none()),
        )
        .inner;
    state.viewport.scale_layout(&mut layout);
    let gap = GAP * state.viewport.zoom().y;
    staff.gap = gap;
    let mut onsets: Vec<u64> = voices
        .iter()
        .chain(&others)
        .flat_map(|notes| notes.iter())
        .map(|n| n.tick)
        .collect();
    if super::meta_text::guide_track(loaded, &[track]).is_some() {
        onsets.extend(cat_smf_editor::score::chord_guide::chords(&loaded.music).map(|e| e.tick));
    }
    onsets.sort_unstable();
    onsets.dedup();
    let end = (layout.size.x / layout.scale) as u64;
    let spacing = spacing::Spacing::new(
        spacing::bars(loaded, track, end, ppqn),
        &onsets,
        layout.scale,
        gap,
    );
    let comments_height = COMMENTS.max(score::comment_height(
        ui.painter(),
        loaded,
        &[0, track],
        |tick| spacing.x(tick),
    ));
    let timeline = state.viewport.binding(&spacing, end);
    let (area, navigated) =
        state
            .viewport
            .minimap_on(ui, area, &overview, tempos.layers(), playing, &timeline);
    following.minimap(&mut app.playback.follow, navigated);
    let left_tick = spacing.tick(state.viewport.scroll.x.max(0.0));
    let sharps = loaded
        .keys
        .map(track)
        .and_then(|k| k.at(left_tick))
        .map_or(0, |k| k.sharps());
    let strip = egui::Rect::from_min_max(
        area.min,
        egui::pos2(
            area.left() + gap * (4.6 + 1.1 * f32::from(sharps.unsigned_abs())),
            area.bottom(),
        ),
    );
    let area = area.with_min_x(strip.right());
    let mut repeat_action = None;
    let mut clicked = None;
    let mut panel = area;
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ui.spacing_mut().scroll.floating = false;
        let bar = ui.spacing().scroll.allocated_width();
        let mut scrollbar = egui::Rect::from_min_max(area.min, area.max - egui::Vec2::splat(bar))
            .shrink2(egui::Vec2::splat(BUTTON));
        scrollbar.min.y += repeat::HEIGHT;
        let mut scroll = egui::ScrollArea::both()
            .id_salt("staff")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .scroll_bar_rect(scrollbar)
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            );
        let pending = state.viewport.pending.take();
        let center = |tick: u64| (spacing.x(tick) - (area.width() - bar) / 2.0).max(0.0);
        if let Some(tick) = following.tick() {
            scroll = scroll.scroll_offset(egui::vec2(
                center(tick),
                pending.unwrap_or(state.viewport.scroll).y,
            ));
        } else if reveal && !navigated {
            scroll = scroll.scroll_offset(egui::vec2(center(cursor), state.viewport.scroll.y));
        } else if let Some(offset) = pending {
            scroll = scroll.scroll_offset(offset);
        }
        let output = scroll.show_viewport(ui, |ui, visible| {
            let (whole, response) = ui.allocate_exact_size(
                egui::vec2(
                    layout.size.x.max(visible.width()),
                    (comments_height + staff.height() + gap).max(visible.height() - repeat::HEIGHT)
                        + repeat::HEIGHT,
                ),
                egui::Sense::click(),
            );
            let screen = egui::Rect::from_min_max(
                whole.min + visible.min.to_vec2(),
                whole.min + visible.max.to_vec2(),
            );
            ui.painter().rect_filled(screen, 0.0, palette.paper);
            let row = egui::Rect::from_min_size(
                egui::pos2(whole.left(), screen.top()),
                egui::vec2(whole.width(), repeat::HEIGHT),
            );
            repeat_action = timeline.repeat(ui, row, range, &mut state.repeat_drag);
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                clicked = Some(spacing.tick(pos.x - whole.left()));
            }
            let painter = ui
                .painter()
                .with_clip_rect(screen.with_min_y(row.bottom()).intersect(ui.clip_rect()));
            staff.top = whole.top() + repeat::HEIGHT + comments_height;
            let x = |tick: u64| whole.left() + spacing.x(tick);
            staff.lines(&painter, screen.x_range(), palette.lines);
            for &(beat_x, beat) in &layout.beats {
                if beat == 1 {
                    staff.system_line(&painter, whole.left() + beat_x, 1.0, palette.lines);
                }
            }
            score::comments(
                &painter,
                loaded,
                &[0, track],
                x,
                whole.top() + repeat::HEIGHT + 2.0,
                palette.comments,
            );
            let shown = egui::Rangef::new(screen.left() - 4.0 * gap, screen.right() + 2.0 * gap);
            let beat = |tick| spacing.beat(tick, ppqn);
            for notes in &others {
                let gray = |_: &score::Note| palette.others;
                voice(&staff, &painter, notes, x, shown, beat, ppqn, gray);
            }
            let color = |note: &score::Note| {
                let lit = score::lit(note.tick, note.end, playing);
                palette.note(state.light, note.color, lit)
            };
            for notes in &voices {
                voice(&staff, &painter, notes, x, shown, beat, ppqn, color);
            }
            lyrics::draw(&staff, &painter, &lyrics, x, palette.ink);
            if let Some(tick) = playing {
                painter.vline(
                    x(tick),
                    screen.y_range(),
                    egui::Stroke::new(2.0_f32, repeat::PLAYHEAD),
                );
            }
        });
        panel = output
            .inner_rect
            .with_min_y(output.inner_rect.top() + repeat::HEIGHT);
        state
            .viewport
            .finish(ui, area, panel, output.state.clamped_offset());
    });
    clefs(
        &ui.painter()
            .with_clip_rect(strip.with_min_y(panel.top()).with_max_y(panel.bottom())),
        strip,
        &staff,
        sharps,
        &palette,
    );
    let solo = mml::show(
        ui,
        &mml,
        track,
        playing,
        state.mml_track != Some(track),
        state.mml_measure != measure,
    );
    state.mml_track = Some(track);
    state.mml_measure = measure;
    if let Some(tick) = app.staff.viewport.seek.take() {
        crate::view::timeline_domain::click(
            crate::view::timeline_controls::Screen::Staff,
            app,
            app.track,
            tick,
        );
    }
    if let Some(tick) = clicked {
        crate::view::beat_audition::start(app, app.track, tick);
    }
    if let (Some(solo), Some(span)) = (solo, measure) {
        crate::play::transport::timeline::solo(app, solo, span);
    }
    if let Some(action) = repeat_action {
        repeat::apply(app, action);
    }
}

/// One track's notes whose head lies in `shown`, with beams where they join.
#[allow(clippy::too_many_arguments)]
fn voice(
    staff: &Staff,
    painter: &egui::Painter,
    notes: &[score::Note],
    x: impl Fn(u64) -> f32 + Copy,
    shown: egui::Rangef,
    beat: impl Fn(u64) -> (usize, u64),
    ppqn: u16,
    color: impl Fn(&score::Note) -> Color32 + Copy,
) {
    let groups = beam::groups(notes, ppqn, beat);
    let mut beamed = vec![false; notes.len()];
    for group in &groups {
        beamed[group.clone()].fill(true);
    }
    for (note, &beamed) in notes.iter().zip(&beamed) {
        if shown.contains(x(note.tick)) {
            staff.note(painter, x(note.tick), note, color(note), !beamed);
        }
    }
    for group in groups {
        let (first, last) = (x(notes[group.start].tick), x(notes[group.end - 1].tick));
        if last >= shown.min && first <= shown.max {
            beam::draw(staff, painter, &notes[group], x, color);
        }
    }
}

/// The part that does not scroll: clefs and key signature on both staves.
fn clefs(painter: &egui::Painter, strip: egui::Rect, staff: &Staff, sharps: i8, palette: &Palette) {
    let gap = staff.gap;
    painter.rect_filled(strip, 0.0, palette.paper);
    staff.lines(
        painter,
        egui::Rangef::new(strip.left() + gap * 0.5, strip.right()),
        palette.lines,
    );
    staff.system_line(painter, strip.left() + gap * 0.5, 1.5, palette.lines);
    let pen = |step: i32, x: f32| glyphs::Pen {
        painter,
        origin: egui::pos2(strip.left() + x * gap, staff.y(step)),
        gap,
        color: palette.ink,
    };
    pen(notation::TREBLE_BOTTOM + 2, 1.6).treble_clef();
    pen(notation::BASS_BOTTOM + 6, 1.1).bass_clef();
    let alter = if sharps > 0 { 1 } else { -1 };
    for (i, step) in notation::key_steps(sharps).into_iter().enumerate() {
        let x = 3.9 + 1.1 * i as f32;
        pen(step, x).accidental(alter);
        pen(step - 14, x).accidental(alter);
    }
}
