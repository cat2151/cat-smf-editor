# ADR 0027: 画面の文言を日本語と英語の catalog に置き、起動時に言語を決める

- 状態: 採用
- 決定者: user（2カ国語対応を repl-plugin-player と同じ仕組みで全アプリに入れる。下の AI の設計を全項目承認。ja は今の文をそのまま使い、日本語側の文言は user が使って直すかを決める。en の訳は AI に任せる。相関・スペクトラム・リサジューの表示は英語のままでよい）。lib に置くこと・初期化前の言語・palette の書き方・検査の形は AI の設計
- 関連: `../repl-plugin-player/docs/adr/`（移植元の i18n）、[ADR 0019](0019-command-palette-covers-all-screens.md)（palette の文言を1つの TOML に置く）

## 決定

- 画面の文言は `locales/ja.toml`・`locales/en.toml`（flat な TOML、`{$name}` の placeholder）に置き、`include_str!` で埋め込む。code は `cat_smf_editor::i18n::t(key)` と `render(key, &[(name, value)])` で読む。両 catalog のキー集合と各キーの placeholder 集合は test で一致させる。
- 言語は起動時に1回だけ決める。`--lang ja|en` があればそれ、無ければ Windows の UI 言語が日本語なら ja、それ以外は en。実行中の切り替えと設定項目は作らない。
- i18n は lib に置く。画面へ出るエラー文が lib（`message.rs`・`score/`・`edit/`）にあるため。
- 初期化前と test では en を読み、panic しない。`tests/` の結合テストは lib を `cfg(test)` 無しで build するので、初期化前の panic だと落ちる。
- 対象は画面に出る文言（ラベル・ボタン・tooltip・help・status・画面に出すエラー・窓の題名）。ログ・stderr・`--help`・SMF に書く text・VOICEVOX に渡す歌詞は対象外。
- palette の名前・tooltip・画面名は `config/command-palette.toml` に `{ ja = "...", en = "..." }` で書く（ADR 0019 の「1つの TOML」を保つ）。表示していない方の言語の名前も検索の対象にする。
- 訳語: ja は今の文をそのまま使う（今英語の文は ja も同じ英語）。機能名（palette の画面名と、Loop・Swing・A-B repeat などの機能名・音楽用語）と、キー名だけの文字列は catalog に入れず literal のまま両言語で同じにする。
- 新しい画面の文言は両 catalog にキーを足して書く。src に書いた literal は下の検査が落とす。
- `../cat-plugin-player/shared/` の文言は変えない（cat-plugin-player も使うコードで、そちらの i18n と一緒に決める）。
- font は言語に関係なく日本語 font を足す（英語でも track 名・歌詞が日本語のことがある）。

## 却下した案

- `%LOCALAPPDATA%` の上書き file（repl の overlay）・repo 内 exe が `locales/` を読み直す仕組み: 無くても2カ国語は成立する。
- palette の文言を `locales/` に移す: palette の定義が TOML と catalog の2系統に分かれる。
- `message.rs` の const を残す: const は実行時に言語を選べない。

## 検査

- `tests/screen_text.rs` が `src/` の test 以外の `.rs` を Rust の字句で読み、文字列 literal に日本語が無いこと（VOICEVOX に渡す歌詞だけ allowlist）と、widget の呼び出しに英字の literal を直接渡していないこと（キー名だけの物・機能名・描かない id だけ allowlist）を見る。行単位の検索は改行を含む literal と `#[cfg(test)]` の境目を見分けられない。
- 画面ごとの描画 test は en で描き、描いた text に日本語が無いことを見る。tooltip は `Memory::set_everything_is_visible(true)` の context で描くと hover なしに出る。

## 罠

- modal を開いた最初の pass とその tooltip の最初の pass は不可視の sizing pass なので、tooltip を読むのは3回目の描画から。
- `set_everything_is_visible(true)` の context では録音鍵盤の companion 窓が何も描かない。通常の描画の text と合わせて集める。
- test の closure 引数を `t` と名付けた所で `t("key")` を呼ぶと shadow で compile error になる。
