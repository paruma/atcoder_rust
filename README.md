# AtCoder Rust (paruma184)

https://atcoder.jp/users/paruma184

## ライセンス

このリポジトリは [CC0-1.0](LICENSE) で提供します。

## スニペットの更新


```sh
sh tools/snippet.sh
```

## oj の使い方

```sh
uv sync
source .venv/bin/activate
```

## oj の補助ツールの使い方

以下を実行すると、ojt, ojs などの oj 補助ツールが使える。

```sh
source tools/shell.sh
```

`q` で問題やコンテストのディレクトリに移動できる。zsh では Tab でコンテスト名と問題名を補完できる。

```sh
q abc488 f  # どこからでも ABC488 の F 問題へ
q a         # 同じコンテストの A 問題へ
q abc488    # ABC488 のディレクトリへ
q f         # そこから F 問題へ
```

## oj でのログイン方法

aclogin を使う。詳細は以下のツイートを参照

https://x.com/kymn_/status/1901924409662685347

## テストカバレッジ

ブラウザで見る

```sh
cargo llvm-cov --open --package mylib --lib -- --include-ignored
```


VSCode で見る

```sh
cargo llvm-cov --lcov --output-path lcov.info --package mylib --lib -- --include-ignored 
```
