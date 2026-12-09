//! VOICEVOX の歌い手の解決と、歌唱入力の分割。
//!
//! HTTP と合成は各 app が持つ。歌い手の解決は `/singers` の本文を受け取るので、
//! HTTP client の版や TLS の有無を app ごとに選べる。
use serde::{Deserialize, Serialize};

pub mod phrase;

/// engine の既定の port（VOICEVOX 本体と同じ）。cat-smf-editor の `settings.toml` に
/// `voicevox_port` が無いときに使う。
pub const DEFAULT_PORT: u16 = 50021;

/// 既定の歌い手（ずんだもん）。
pub const DEFAULT_CHARACTER: &str = "ずんだもん";
pub const ZUNDAMON_UUID: &str = "388f246b-8c41-4ac1-8e2d-5d79f3ff56d9";
/// `/frame_synthesis` に渡す既定の style（ずんだもん ハミング ノーマル）。
pub const DEFAULT_STYLE: u32 = 3003;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Voice {
    pub speaker_uuid: String,
    pub name: String,
    pub style_id: u32,
    pub style_name: String,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            speaker_uuid: ZUNDAMON_UUID.into(),
            name: DEFAULT_CHARACTER.into(),
            style_id: DEFAULT_STYLE,
            style_name: "ノーマル".into(),
        }
    }
}

impl Voice {
    pub fn label(&self) -> String {
        format!("{} / {}", self.name, self.style_name)
    }

    pub fn same_style(&self, other: &Self) -> bool {
        self.speaker_uuid == other.speaker_uuid && self.style_id == other.style_id
    }
}

/// `/singers` の本文から歌える声を並べる。ずんだもん ノーマルが先頭で、他は engine の順。
///
/// 歌えるのは `frame_decode` の style だけ。`singing_teacher` は query を作る側で、`talk` は歌えない。
pub fn voices(singers_json: &str) -> Result<Vec<Voice>, String> {
    #[derive(Deserialize)]
    struct Singer {
        name: String,
        speaker_uuid: String,
        styles: Vec<Style>,
    }
    #[derive(Deserialize)]
    struct Style {
        name: String,
        id: u32,
        #[serde(rename = "type")]
        kind: String,
    }
    let singers: Vec<Singer> =
        serde_json::from_str(singers_json).map_err(|e| format!("VOICEVOX /singers: {e}"))?;
    let mut voices: Vec<_> = singers
        .into_iter()
        .flat_map(|s| {
            s.styles
                .into_iter()
                .filter(|v| v.kind == "frame_decode")
                .map(move |v| Voice {
                    speaker_uuid: s.speaker_uuid.clone(),
                    name: s.name.clone(),
                    style_id: v.id,
                    style_name: v.name,
                })
        })
        .collect();
    voices.sort_by_key(|v| {
        (
            v.name != DEFAULT_CHARACTER,
            !v.same_style(&Voice::default()),
        )
    });
    Ok(voices)
}

/// 名前で声を選べなかった理由。文言は app が自分の言語で組み立てる。
#[derive(Debug, PartialEq, Eq)]
pub enum Unresolved {
    /// 名前の指定が無いときに使う style id が、一覧に無い。
    Selected(u32),
    /// `available` は一覧にあるキャラ名（重複なし・一覧の順）。
    Character {
        character: String,
        available: Vec<String>,
    },
    /// `available` はそのキャラの style 名（一覧の順）。
    Style {
        character: String,
        style: String,
        available: Vec<String>,
    },
}

/// `character`・`style` の名前で声を選ぶ。名前が欠けた部分は `selected`（style id）の声で補う。
///
/// - 両方無し → `selected`
/// - `character` だけ → そのキャラの先頭の style
/// - `style` だけ → `selected` のキャラのその style
pub fn resolve<'a>(
    voices: &'a [Voice],
    selected: u32,
    character: Option<&str>,
    style: Option<&str>,
) -> Result<&'a Voice, Unresolved> {
    let selected_voice = || {
        voices
            .iter()
            .find(|v| v.style_id == selected)
            .ok_or(Unresolved::Selected(selected))
    };
    let character = match character {
        Some(name) => name.to_owned(),
        None if style.is_none() => return selected_voice(),
        None => selected_voice()?.name.clone(),
    };
    let mut styles = voices.iter().filter(|v| v.name == character).peekable();
    if styles.peek().is_none() {
        let mut available: Vec<String> = Vec::new();
        for voice in voices {
            if !available.contains(&voice.name) {
                available.push(voice.name.clone());
            }
        }
        return Err(Unresolved::Character {
            character,
            available,
        });
    }
    let Some(style) = style else {
        return Ok(styles.next().expect("peeked"));
    };
    let styles: Vec<&Voice> = styles.collect();
    styles
        .iter()
        .find(|v| v.style_name == style)
        .copied()
        .ok_or_else(|| Unresolved::Style {
            character,
            style: style.to_owned(),
            available: styles.iter().map(|v| v.style_name.clone()).collect(),
        })
}

#[cfg(test)]
mod tests;
