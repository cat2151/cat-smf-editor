//! Detect the MML half without letting the permissive MML parser consume lyric text.

use std::sync::LazyLock;

fn is_mml(text: &str) -> bool {
    static SYNTAX: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?x)^(?:\s|[cdefgabCDEFGABrR][+-]?\d*\.*|o\d+|l\d+\.*|[tv@]\d+|(?:kt|KT)-?\d+|[<>;]|'(?:\s|[<>]|[cdefgabCDEFGAB][+-]?\d*\.*)+')+$",
        )
        .unwrap()
    });
    !text.is_empty()
        && SYNTAX.is_match(text)
        && text.chars().any(|c| "cdefgabrCDEFGABR".contains(c))
}

/// Prefer the longest complete MML half. Equally plausible orders require correction.
pub fn split(text: &str) -> Result<(&str, &str), String> {
    let mut candidates = Vec::new();
    for (at, _) in text.char_indices().skip(1) {
        let left = text[..at].trim();
        let right = text[at..].trim();
        if left.is_empty() || right.is_empty() {
            continue;
        }
        // A boundary is whitespace or the transition between MML and native lyric text.
        let before = text[..at].chars().next_back().unwrap();
        let after = text[at..].chars().next().unwrap();
        if !before.is_whitespace()
            && !after.is_whitespace()
            && before.is_ascii() == after.is_ascii()
        {
            continue;
        }
        if is_mml(left) {
            candidates.push((left, right));
        }
        if is_mml(right) {
            candidates.push((right, left));
        }
    }
    candidates.sort_by_key(|(mml, _)| std::cmp::Reverse(mml.len()));
    candidates.dedup();
    let Some(&(mml, lyrics)) = candidates.first() else {
        return Err("MMLと歌詞を入力してください（例: o5 l2 c d どん）".into());
    };
    if is_mml(lyrics) {
        return Err("MMLと歌詞の区別がつきません".into());
    }
    Ok((mml, lyrics))
}

/// Kana lyrics following the melody can select singing in a mixed-input player.
pub fn has_kana_suffix(input: &str, lyrics: &str) -> bool {
    let kana = |c| matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヺ' | 'ー' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ');
    input.trim_end().ends_with(lyrics)
        && lyrics.chars().any(kana)
        && lyrics.chars().all(|c| kana(c) || c.is_whitespace())
}

/// Small kana that join the previous character into one mora.
const SMALL: &str = "ゃゅょぁぃぅぇぉゎャュョァィゥェォヮ";

/// One mora per character, except that small kana join the one before. Whitespace only separates.
pub fn moras(text: &str) -> Vec<String> {
    let mut moras: Vec<String> = Vec::new();
    let mut joinable = false;
    for c in text.chars() {
        if c.is_whitespace() {
            joinable = false;
            continue;
        }
        match moras.last_mut() {
            Some(last) if joinable && SMALL.contains(c) => last.push(c),
            _ => moras.push(c.to_string()),
        }
        joinable = true;
    }
    moras
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_orders_and_spaces_inside_each_half() {
        for text in [
            "o5 l2 c d ど ん",
            "ど ん o5 l2 c d",
            "o5 l2 c dど ん",
            "ど んo5 l2 c d",
        ] {
            assert_eq!(split(text).unwrap(), ("o5 l2 c d", "ど ん"));
        }
        assert_eq!(split("c4 hello world").unwrap(), ("c4", "hello world"));
        assert!(split("o5 l2").is_err());
        assert!(split("c4 d4").is_err());
    }

    #[test]
    fn only_kana_after_the_melody_select_singing() {
        let detects = |text| split(text).is_ok_and(|(_, lyrics)| has_kana_suffix(text, lyrics));
        assert!(detects("c d あイ "));
        assert!(detects("c dきゃー"));
        assert!(!detects("あい c d"));
        assert!(!detects("c4 hello"));
        assert!(!detects("c d"));
        assert!(!detects("Isus4-I"));
    }
}
