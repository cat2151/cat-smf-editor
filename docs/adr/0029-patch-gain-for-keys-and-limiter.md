# ADR 0029: 鍵盤と試聴は音色ごとに音量を揃え、出力の最後に limiter を掛ける

- 状態: 採用（目標の音量・補正の範囲・ceiling は暫定値）
- 決定者: user（この app でも音色を替えたときの音量差と音割れを防ぐこと、audio-plugin-keyboard の処理を共有のコードで使うこと）。曲の再生を対象から外すことは AI の設計
- 関連: audio-plugin-keyboard の ADR 0019（測り方と理由）、[0004](0004-master-effects-in-conductor-track.md)・[0006](0006-instrument-layers-and-patch-state-cache.md)（信号順）、[0022](0022-parallel-part-rendering.md)

## 決定

- 処理は `../cat-plugin-player/shared/auto_gain.rs` を使う。
- Virtual MIDI keyboard と、鍵や音色の試聴では、track effect の後・track gain の前で part ごとに音量を揃え、Master auto gain は掛けない。
- 曲・pattern の再生と書き出しは、Master auto gain のまま変えない。
- どちらも metronome を足した後に limiter を掛ける。limiter は Master auto gain の switch に従わない。
- 停止の command では、直前に鳴っていた側の扱いを続ける。

## 理由

- 曲の track を1本ずつ揃えると、user が作った音量のバランスが消える。
- Master auto gain は補正の範囲が狭く上げるのが遅いので、音色を替えながら聴くときの音量差が残る。
- 出力は ±1.0 で切り捨てていたので、超えた分が割れていた。
- 停止で扱いを切り替えると、余韻の音量が跳ぶ。

## 却下した案

- **Master auto gain を共有の処理に置き換える。** 曲で一番大きい所を基準に gain が下がったまま戻らないので、曲の聴こえ方が変わる。

## 結果

- -1 dBFS を超える曲は、超えた所だけ limiter で下がる。書き出した WAV も同じ。
