# KNOWN-ISSUES（AI が気づいて残した件）

- Virtual MIDI keyboard で Ctrl+V（Velocity）と Ctrl+X（Effects）を押しても何も起きないおそれがある（`clipboard_shortcuts` が既定の true のままで、eframe 0.38 がこれらをクリップボード操作に変える。同じ構成の audio-plugin-keyboard では実 exe で確かめた。ここでは実機未確認。`clipboard_shortcuts: false` にすると palette などの貼り付けが壊れるので、鍵盤で `Event::Paste`・`Event::Cut` を受ける形で直す）
- UAPMD project として書き出した file の音色の `label` に、OB-Xf は `.fxp:o`、ほかの音源は拡張子が残る（`src/uapmd_project/export/graph.rs` が `.fxp` だけを落とす。label が受け手の画面に出るかは未確認）
- 試聴の音が鳴っている間に CLAP 音源の parameter の一覧を開くと、ごくまれにアプリが落ちるおそれがある（`src/play/audition_parameters.rs` の `parameter_catalog` が、audio thread を止めずに一覧を作る。その間に音源が parameter の変更を出すと、同じ対応表を2つの thread が書く。コードを読んだ結論で、再現はしていない）
- `cargo test --bin cat-smf-editor` を全部回すと、voicevox のテストが1件だけ、まれに落ちることがある（2026-12-22 に1回。テスト名の記録が無く、原因は未調査。次に落ちたらテスト名と assert の値を控える）
- `cargo test` がごくまれに、どのテストの失敗とも出ずに `STATUS_ACCESS_VIOLATION` で落ちることがある（lib のテストを16回走らせて1回。落ちたとき終わっていなかったのは surge_data_home・uapmd_project・voicevox::engine・pitches のテスト。原因は未確認で、アプリで同じことが起きるかも分からない）
