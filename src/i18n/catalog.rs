use super::*;

pub(super) const EMBEDDED_EN: &str = include_str!("../../locales/en.toml");
pub(super) const EMBEDDED_JA: &str = include_str!("../../locales/ja.toml");

fn parse(source: &str, name: &str) -> Result<Messages, String> {
    toml::from_str(source).map_err(|e| format!("{name}: {e}"))
}

/// Both catalogs must have the same keys, and each key the same placeholders.
pub(super) fn parse_pair(en: &str, ja: &str) -> Result<(Messages, Messages), String> {
    let en = parse(en, "en.toml")?;
    let ja = parse(ja, "ja.toml")?;
    if let Some(key) = en.keys().find(|k| !ja.contains_key(*k)) {
        return Err(format!("ja.toml lacks {key}"));
    }
    if let Some(key) = ja.keys().find(|k| !en.contains_key(*k)) {
        return Err(format!("en.toml lacks {key}"));
    }
    for (key, text) in &en {
        let expected = placeholders(text).map_err(|e| format!("en.toml: {key}: {e}"))?;
        let actual = placeholders(&ja[key]).map_err(|e| format!("ja.toml: {key}: {e}"))?;
        if expected != actual {
            return Err(format!("Placeholders differ between catalogs: {key}"));
        }
    }
    Ok((en, ja))
}

impl Catalog {
    pub(super) fn embedded(language: &'static str) -> Result<Self, String> {
        let (en, ja) = parse_pair(EMBEDDED_EN, EMBEDDED_JA)?;
        Ok(Self {
            language,
            messages: if language == "ja" { ja } else { en },
        })
    }
}
