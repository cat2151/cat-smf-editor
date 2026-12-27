//! Layer-aware runtime settings and the reference-only SMF boundary.
pub use super::layer_track::{Patch, ResolvedLayer, write};
pub fn read(
    track: &crate::model::Track,
    roots: &mut dyn crate::patch_roots::Roots,
) -> Result<Patch, String> {
    let mut patch = Patch::resolve(crate::instrument_layers::read(track, roots)?, |_| {
        Err(crate::i18n::t("patch_state_requires_session").into())
    })?;
    patch.drums = super::drums::read(track)?;
    patch.validate()?;
    Ok(patch)
}

pub use crate::instrument_layers::PREFIX;
