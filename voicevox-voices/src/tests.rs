use super::*;

#[test]
fn zundamon_normal_leads_without_reordering_other_characters() {
    let voices = voices(r#"[
        {"name":"四国めたん","speaker_uuid":"m","styles":[{"name":"ノーマル","id":3000,"type":"frame_decode"}]},
        {"name":"ずんだもん","speaker_uuid":"388f246b-8c41-4ac1-8e2d-5d79f3ff56d9","styles":[{"name":"あまあま","id":3002,"type":"frame_decode"},{"name":"ノーマル","id":3003,"type":"frame_decode"}]},
        {"name":"春日部つむぎ","speaker_uuid":"t","styles":[{"name":"ノーマル","id":3004,"type":"frame_decode"}]}]"#).unwrap();
    assert_eq!(
        voices.iter().map(|v| v.style_id).collect::<Vec<_>>(),
        [3003, 3002, 3000, 3004]
    );
}

#[test]
fn catalog_keeps_all_frame_decoders_and_excludes_talk_and_teachers() {
    let voices = voices(
        r#"[
        {"name":"A","speaker_uuid":"a","styles":[
            {"name":"Normal","id":1,"type":"frame_decode"},
            {"name":"Sweet","id":2,"type":"frame_decode"},
            {"name":"Talk","id":3,"type":"talk"}]},
        {"name":"B","speaker_uuid":"b","styles":[
            {"name":"Normal","id":4,"type":"frame_decode"},
            {"name":"Teacher","id":5,"type":"singing_teacher"}]}]"#,
    )
    .unwrap();
    assert_eq!(
        voices.iter().map(|v| v.style_id).collect::<Vec<_>>(),
        [1, 2, 4]
    );
    assert_eq!(voices[2].speaker_uuid, "b");
}

fn catalog() -> Vec<Voice> {
    voices(
        r#"[
        {"name":"ずんだもん","speaker_uuid":"z","styles":[
            {"name":"ノーマル","id":3003,"type":"frame_decode"},
            {"name":"あまあま","id":3002,"type":"frame_decode"}]},
        {"name":"東北ずん子","speaker_uuid":"t","styles":[
            {"name":"ノーマル","id":3010,"type":"frame_decode"},
            {"name":"あまあま","id":3011,"type":"frame_decode"}]},
        {"name":"波音リツ","speaker_uuid":"r","styles":[
            {"name":"クイーン","id":3065,"type":"frame_decode"}]}]"#,
    )
    .unwrap()
}

fn id(result: Result<&Voice, Unresolved>) -> u32 {
    result.unwrap().style_id
}

#[test]
fn names_fill_in_from_the_selected_voice() {
    let voices = catalog();
    assert_eq!(id(resolve(&voices, 3011, None, None)), 3011);
    assert_eq!(id(resolve(&voices, 3011, Some("ずんだもん"), None)), 3003);
    assert_eq!(id(resolve(&voices, 3011, Some("波音リツ"), None)), 3065);
    assert_eq!(id(resolve(&voices, 3011, None, Some("ノーマル"))), 3010);
    assert_eq!(id(resolve(&voices, 3003, None, Some("あまあま"))), 3002);
    assert_eq!(
        id(resolve(&voices, 3003, Some("東北ずん子"), Some("あまあま"))),
        3011
    );
}

#[test]
fn unknown_names_list_what_can_be_used() {
    let voices = catalog();
    assert_eq!(
        resolve(&voices, 3003, Some("春日部つむぎ"), None),
        Err(Unresolved::Character {
            character: "春日部つむぎ".into(),
            available: vec!["ずんだもん".into(), "東北ずん子".into(), "波音リツ".into()],
        })
    );
    assert_eq!(
        resolve(&voices, 3003, Some("波音リツ"), Some("ノーマル")),
        Err(Unresolved::Style {
            character: "波音リツ".into(),
            style: "ノーマル".into(),
            available: vec!["クイーン".into()],
        })
    );
    assert_eq!(
        resolve(&voices, 9, None, None),
        Err(Unresolved::Selected(9))
    );
    assert_eq!(
        resolve(&voices, 9, None, Some("ノーマル")),
        Err(Unresolved::Selected(9))
    );
    assert_eq!(
        id(resolve(&voices, 9, Some("ずんだもん"), Some("あまあま"))),
        3002
    );
}

/// `VOICEVOX_SINGERS_JSON` に engine の `/singers` の本文を保存した file を渡すと走る。
#[test]
fn engine_catalog_parses_and_resolves_every_voice_by_name() {
    let Ok(path) = std::env::var("VOICEVOX_SINGERS_JSON") else {
        return;
    };
    let voices = voices(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(voices[0].same_style(&Voice::default()), "{:?}", voices[0]);
    for voice in &voices {
        let found = resolve(
            &voices,
            DEFAULT_STYLE,
            Some(&voice.name),
            Some(&voice.style_name),
        );
        assert_eq!(found, Ok(voice));
    }
    println!("{} voices", voices.len());
}
