# ADR 0028: 前に使っていた配置や preset を一覧から選び、確定した配置を保存する

- 状態: 採用
- 決定者: user（`../repl-plugin-player` の layout history と layout preset を移植する。palette で `layout` と打てば出す。ADR 0026 の「手で動かした配置は保存しない」を、配置の履歴・一覧・確定した配置の保存の範囲だけ覆す。下の AI の設計を全項目承認）。保存先の形・控える契機・`layout-auto.toml` との読み分け・pin のキー・preset ファイルの形と初期 preset の中身は AI の設計
- 関連: `docs/adr/0026-panes-on-egui-tiles.md`、`docs/presentation.md`、`../repl-plugin-player/docs/adr/0006-dock-with-egui-tiles.md`

## 決定

- palette の `Screen::Global` に「Layout history」（`layout.show-history`）を置き、外部エディタの登録と無関係に出す。
- 一覧は別 OS 窓（`presentation::Native::LayoutPicker`）。↑↓ で選んだ配置を本体と dock window にその場で出し（ファイルは書かない）、Enter で確定、Esc と窓を閉じる操作で開く前の配置に戻す。行は「Layout before preview」（開いた時の見た目。drag 後の木を含む）→「Default layout」→ 控えた配置（pin したものが先、各群で新しい順）。
- 控えは `%LOCALAPPDATA%\cat-smf-editor\layouts\` に1件1ファイル（`{timestamp19桁}_{NNN}.toml`、`.lock` で排他）。中身は `layout.toml` と同じ形式に top-level の `name`・`pinned` を足したもの。読み直した配置が同じなら書かない（名前・pin は比べない）。
- 控える契機は、確定の前・app の終了時・`layout.toml` の読み直しで配置が変わる直前の3つ。どれも drag 後の見た目を控える。確定の前の控えに失敗したら確定しない。
- 確定した配置は app が `%LOCALAPPDATA%\cat-smf-editor\layout-auto.toml` に書く。`layout.toml` と `layout-auto.toml` は mtime の新しい方を使う（同時刻なら `layout.toml`）。手で `layout.toml` を保存すればそれが効き、一覧で確定すればそれが効く。
- `layout.toml` は今までどおり app が書かない。
- 名前は F2、pin は `P` キーと行のボタンで切り替え、snapshot 自身に書く。
- drag で動かした配置は今までどおり自動では保存しない。次の起動で戻したいときは一覧から選ぶ。
- 同じ一覧窓で preset も選べる。palette の `Screen::Global` に「Layout presets」（`layout.show-presets`）を置き、行は「Layout before preview」→ `layout-presets.toml` の preset。プレビュー・Esc・確定（開く前の配置を控えてから `layout-auto.toml` を書く）は history と同じ経路を通る。
- preset は repo root の手書き `layout-presets.toml`（app は書かない）。`[[preset]]` ごとに `name` と、`layout.toml` と同じ `[preset.root]`・`[[preset.window]]` を持ち、`layout.toml` と同じ検査を通す。exe に埋め込み、repo 内の exe はディスクのファイルを一覧を開くたびに読む。名前の無い preset は `#N` の error 行にして、他の preset は使う。
- preset は main 窓の位置・大きさを持たない（`layout.toml` に main 窓の項目が無い）。app の中で preset を保存・改名・pin しない。

## 理由

- ADR 0026 で自動保存を却下したのは小さく始めるためだった。計画のフェーズが進み、UX 検証の結果、機能を実現するのが良いと user が判断した。
- ADR 0026 のもう一つの理由「アプリが user の `layout.toml` を書き換えない」は、確定を別ファイルに書くことで守る。コメント入りの手書きファイルを app が書き潰さない。
- 確定が再起動で消えると、一覧で戻す意味が無い。
- 控えないと、`layout.toml` を保存した時や一覧のプレビューで木が作り直された時に、drag で作った配置が黙って消える。
- preset の書き方を `layout.toml` と揃えるのは、覚え直しを無くし、同じ検査を共有するため。
- pin をキーでも切り替えるのは、新しい編集機能をキーボードで完結させる決まりのため（repl は mouse だけ）。一覧窓の文字入力欄は改名中しか無いので `P` は衝突しない。

## 却下した案

- 共有 crate に切り出して兄弟 repo と共有する: 切り出しが egui_tiles を使う兄弟 repo 全部に及ぶ。
- 確定を `layout.toml` に書く: user が書いたコメントと手書きの形が消える。
- repl の `config.toml [layout]` のような、自動保存の有無の切替: 却下のまま。
- drag で動かすたびに保存する: ADR 0026 と同じ理由で今回も入れない。
- repl と同時に入った `Ctrl+Tab` のタブ切替を移植する: 既に `Ctrl+PageDown`/`Ctrl+PageUp` があり、ADR 0026 で egui_tiles の `Ctrl+Tab` を切ってある。

## 罠

- プレビューは `Watch` の `spec` だけでなく `candidate` も差し替える。`monitor_placement` のある candidate を poll が 500ms ごとに `spec` へ戻し、プレビューが消える。
- 確定で `layout-auto.toml` を書いた後の mtime を記録し、自分が書いたファイルを読み直さない。読み直すと木が作り直され、控えも走る。
- 一覧を開いている間、keys は一覧の窓へ集めるが、dock window は退避しない（プレビューを見せるため）。
