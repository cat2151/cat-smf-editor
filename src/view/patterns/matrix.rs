use super::*;
use cat_smf_editor::message;
/// User entry to pattern work: an empty library needs a body before arranging.
/// Keep this policy shared by the style chooser and command palette.
pub fn enter(a: &mut App, ctx: &eframe::egui::Context) -> Result<(), String> {
    let music = &a.loaded.as_ref().ok_or(message::no_smf_loaded())?.music;
    if cat_smf_editor::score::pattern::Catalog::read(music)?
        .patterns
        .is_empty()
    {
        library::begin_add(a, ctx)
    } else {
        open(a)
    }
}

/// A song with patterns opens on its Song window.
pub fn reveal(a: &mut App) {
    let has_patterns = a.loaded.as_ref().is_some_and(|l| {
        cat_smf_editor::score::pattern::Catalog::read(&l.music)
            .is_ok_and(|c| !c.patterns.is_empty())
    });
    if has_patterns {
        // `open` fails only without a loaded song.
        let _ = open(a);
    }
}

// Raw window opening is internal to patterns; other UI must use `enter`.
pub(super) fn open(a: &mut App) -> Result<(), String> {
    if a.loaded.is_none() {
        return Err(message::no_smf_loaded().into());
    }
    workspace::enable(a);
    a.patterns.workspace.song_cell.focus = true;
    Ok(())
}
