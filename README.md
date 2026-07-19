# atcoder

AtCoder 用のリポジトリ。コンテストごとに cargo プロジェクトを作成して解く。

## コンテスト用プロジェクトの作成

```sh
source .template/new-contest.sh abc468            # リポジトリ直下に作成して移動
source .template/new-contest.sh practice/abc468   # practice 配下に作成して移動
```

`src/bin/a.rs` 〜 `g.rs` (template.rs ベース) と proconio 入りの `Cargo.toml` が生成され、作成先ディレクトリに移動する。
詳細は [.template/README.md](.template/README.md) を参照。
