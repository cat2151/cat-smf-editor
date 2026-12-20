# KNOWN-ISSUES（AI が気づいて残した件）

- Virtual MIDI keyboard で Ctrl+V（Velocity）と Ctrl+X（Effects）を押しても何も起きないおそれがある（`clipboard_shortcuts` が既定の true のままで、eframe 0.38 がこれらをクリップボード操作に変える。同じ構成の audio-plugin-keyboard では実 exe で確かめた。ここでは実機未確認。`clipboard_shortcuts: false` にすると palette などの貼り付けが壊れるので、鍵盤で `Event::Paste`・`Event::Cut` を受ける形で直す）
- UAPMD project として書き出した file の音色の `label` に、OB-Xf は `.fxp:o`、ほかの音源は拡張子が残る（`src/uapmd_project/export/graph.rs` が `.fxp` だけを落とす。label が受け手の画面に出るかは未確認）
