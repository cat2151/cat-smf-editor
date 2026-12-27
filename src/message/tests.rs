use super::*;
use crate::i18n::contains_japanese;

#[test]
fn every_message_has_both_languages() {
    let formatted = [
        audio("x"),
        audio_automation_refresh("x"),
        automation("x"),
        cannot_inspect_macro_routing("x"),
        cannot_read("x", "y"),
        cannot_save("x", "y"),
        cannot_scan("x", "y"),
        invalid_value("x"),
        master("x"),
        track_error(1, "x"),
        unsupported_audio_format("x"),
    ];
    let texts = TEXTS.iter().map(|text| text().to_owned());
    for text in texts.chain(formatted) {
        assert!(!text.is_empty());
        assert!(!contains_japanese(&text), "{text}");
    }
    assert_eq!(cannot_read("a.mid", "gone"), "Cannot read a.mid: gone");
}
