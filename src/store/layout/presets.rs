//! `layout-presets.toml`: named layouts written by hand in the form of `layout.toml`. The app
//! never writes it. A preset that does not read stays listed with its error, so the others can
//! still be chosen.
use super::{File, Spec, build, location};

pub(crate) const FILE: &str = "layout-presets.toml";
const BUNDLED: &str = include_str!("../../../layout-presets.toml");

pub(crate) struct Preset {
    pub name: String,
    pub spec: Result<Spec, String>,
}

/// An exe built in the checkout reads the checkout's file on each call; others use the text
/// bundled at build time.
pub(crate) fn load() -> Result<Vec<Preset>, String> {
    match location::checkout() {
        Some(project) => {
            let path = project.join(FILE);
            std::fs::read_to_string(&path)
                .map_err(|e| format!("{}: {e}", path.display()))
                .and_then(|text| parse(&text))
        }
        None => parse(BUNDLED),
    }
}

/// Fails as a whole only when the file is not TOML or holds keys other than `preset`.
pub(crate) fn parse(text: &str) -> Result<Vec<Preset>, String> {
    let error = |error: String| format!("{FILE}: {error}");
    let mut root: toml::Table = toml::from_str(text).map_err(|e| error(e.to_string()))?;
    if let Some(key) = root.keys().find(|key| *key != "preset") {
        return Err(error(format!("unknown key `{key}`, expected `[[preset]]`")));
    }
    let items = match root.remove("preset") {
        None => Vec::new(),
        Some(toml::Value::Array(items)) => items,
        Some(_) => return Err(error("write each preset as `[[preset]]`".to_owned())),
    };
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let toml::Value::Table(mut layout) = item else {
                return Err(error("write each preset as `[[preset]]`".to_owned()));
            };
            Ok(match layout.remove("name") {
                Some(toml::Value::String(name)) if !name.trim().is_empty() => Preset {
                    name,
                    spec: read(layout),
                },
                _ => Preset {
                    name: format!("#{}", index + 1),
                    spec: Err("a preset needs a `name`".to_owned()),
                },
            })
        })
        .collect()
}

/// One preset's layout, checked as `layout.toml` is.
fn read(layout: toml::Table) -> Result<Spec, String> {
    build(
        toml::Value::Table(layout)
            .try_into::<File>()
            .map_err(|e| e.to_string())?,
    )
}

#[cfg(test)]
mod tests;
