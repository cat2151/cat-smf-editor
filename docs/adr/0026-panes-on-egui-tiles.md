# ADR 0026: paneの配置を `egui_tiles` で描き、手で動かした配置は保存しない

- 状態: 採用（配置の履歴・preset の一覧・確定した配置の保存は `docs/adr/0028-layout-history.md` が置き換え。drag で動かした配置を保存しないことは変わらない）
- 決定者: user（paneの配置を `egui_tiles` にする。`../repl-plugin-player` の実装を参考にする。下のAIの設計を全項目承認）。木の単位・保存しないこと・タブの扱い・既存の呼び出し側との接ぎ方はAIの設計
- 関連: `docs/presentation.md`（paneに置いたviewの表示と入力所有）、`../repl-plugin-player/docs/adr/0006-dock-with-egui-tiles.md`

## 決定

- 本体と各dock windowを、それぞれ `egui_tiles::Tree<ViewKind>` 1つで描く。版は兄弟repoと同じ `=0.19.0` に固定する。
- `layout.toml` の形式・読むだけ・hot reload・誤りの扱いは変えない。木はtomlの `Node` から作り、tomlの中身が変わったとき（`[root]` が無いときはedit modeの切替で既定の配置が変わったときも）だけ作り直す。それ以外は手で動かした木を保つ。
- 手で動かした配置は保存しない。起動時と `layout.toml` を保存したときはtomlの配置に戻る（一覧で確定した配置があれば、起動時は新しい方。ADR 0028）。
- `focus::root` は今の木を `Node` に読み戻して返す。F6の順・折りたたみ・表示中のタブ・退避は手で動かした後の木に従い、約55ある呼び出し側は変えない。
- どのpaneもタブの帯を持つ（`egui_tiles` でdragの取っ手になるのはタブだけ）。ただしpaneが1つだけの窓は帯を出さない（動かす先が無く、縦が減るだけのため）。
- タブの×は出さない。viewを消すのは今までどおり `layout.toml`。
- 本体とdock windowの間の移動は作らない。`egui_tiles` は木をまたいでdragできず、別の操作を足すことになる。`event_list` は本体の木から出ない。
- `title` を書いていないdock windowの題名は、今の木の中身から作る。tomlが付けた題名はuserが選んだ名前なので変えない。
- 折りたたみ（`Ctrl+F6`）は、描くframeだけ畳んだpaneを含む `Linear` のsharesをpxの長さに差し替え、描いた後に戻す（repl-plugin-playerと同じ方式）。畳んだpaneはタブの帯の太さの帯（rowの中では縦の帯）になり、残りを開いたpaneが元の比で分ける。その `Linear` は境界のdragを止める。
- 木は今の配置を反映するとき（最初の非ゼロ音声出力の後）に作る。起動から音が鳴るまでの経路には足さない。

## 却下した案

- 手で動かした配置をファイルへ自動保存する: repl-plugin-playerの方式は約1000行あり、dragの使い勝手を確かめる前に入れる量ではない。アプリがuserのファイルを書き換えないという `layout.toml` の前提も崩れる。
- 本体とdock windowの間を右clickのmenuで移す（repl-plugin-playerの方式）: 新しい操作を足すことになる。移したいときは `layout.toml` を書き換える。
- 自前の分割描画にdragを足す: drop先の表示・合流・境界のdragを作り直すことになり、兄弟repoで使っている `egui_tiles` と二重になる。

## 罠

- 木のidはviewportごとに分ける。同じ番号のtileが別の窓で同じwidget idになる。
- `egui_tiles` の `Ctrl+Tab` のタブ切替とdrag中のpaneの2枚目の描画は切る。前者は表示中のタブの正本を経ずにactiveを変え、後者は同じviewを1frameに2回描いてwidget idが重なる。
- tabの中に分割が入った木は `Node` で書けない。`focus::root` はその中のviewを深さ優先で並べたtabsとして読む（F6の順とどのviewが置かれているかは保たれる）。
