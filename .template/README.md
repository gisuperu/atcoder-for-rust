# .template

コンテスト用の cargo プロジェクトを一括生成するためのテンプレート置き場。

## ファイル構成

| ファイル | 説明 |
| --- | --- |
| `new-contest.sh` | コンテスト用プロジェクトを生成するシェルスクリプト |
| `template.rs` | `src/bin/a.rs` 〜 `g.rs` のベースになるテンプレート |

## new-contest.sh の使い方

```sh
source .template/new-contest.sh <作成先ディレクトリ>
```

例:

```sh
# リポジトリ直下に abc468 を作成して移動
source .template/new-contest.sh abc468

# practice 配下に作成して移動
source .template/new-contest.sh practice/abc468
```

パスはカレントディレクトリからの相対パス(または絶対パス)で指定します。
処理の最後に作成したディレクトリへ `cd` します。この移動をシェルに反映させるため、`./` での通常実行ではなく `source`(または `.`)で実行してください。通常実行でもプロジェクト自体は作成されますが、移動は反映されません(その旨の Note が表示されます)。zsh / bash どちらでも動作します。

### 生成される構成

```
abc468/
├── Cargo.toml        # proconio 0.5.0 を dependencies に追加済み
└── src/
    └── bin/
        ├── a.rs      # template.rs のコピー
        ├── b.rs
        ├── ...
        └── g.rs      # a 〜 g の 7 問分
```

パッケージ名 (`Cargo.toml` の `name`) は作成先ディレクトリ名がそのまま使われます。

### 実行例

```sh
# source 実行なら既に abc468 に移動済み
cargo run --bin a   # a.rs を実行
```

### エラーになるケース

- 引数なし / 2 個以上 → Usage を表示して終了
- 作成先が既に存在する → 上書き防止のためエラー終了

## template.rs について

`proconio::input` と各種 marker (`Bytes`, `Chars`, `Isize1`, `Usize1`) をインポート済みのベースです。
よく使うマクロやユーティリティ関数はここに追記していけば、以降に生成するプロジェクト全部に反映されます。

※ 既に生成済みのプロジェクトには反映されないので注意。
