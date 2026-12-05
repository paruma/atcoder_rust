# AtCoder Rust

コンテスト中は生成 AI を使わない。主な作業はライブラリ開発とコンテスト後のリファクタリング。

## ライブラリ開発

- `src/mylib` を編集するときは [lib-dev-standards](.agents/skills/lib-dev-standards/SKILL.md) を読む。編集後は [code-verifier](.agents/skills/code-verifier/SKILL.md) の手順で検証する。
- キューには [`mod_queue::Queue`](src/mylib/data_structure/queue.rs) を使う。
- `mylib` の API を変更したら、影響を受ける `src/example` と `src/library_checker` のコードを更新する。VS Code 用のスニペットは `sh tools/snippet.sh` で再生成する。過去の解答に展開済みのスニペットは、その解答の更新を依頼された場合に限り編集する。

## 開発ツール

- Cargo ワークスペースの構成と依存バージョンはルートの `Cargo.toml` を参照する。
- `tools/contest.py` と `tools/shell.sh` は人間用。エージェントの作業では実行しない。

## 文書

- 数学を含むノートや解説を書くときは [数学文書の執筆ガイド](.claude/docs/math-writing-guide.md) を読む。
- Notion を編集するときは [Notion の編集ガイド](.claude/docs/NOTION-EDITING.md) を読む。

## Git

- コンテスト中の誤 push を防ぐため、普段はリモートを登録しない。必要な作業の直前に `git remote add origin git@github.com:paruma/atcoder_rust.git` で登録し、作業後に `git remote remove origin` で削除する。
- コミットメッセージは日本語で書く。3 行目以降に変更内容を書き、変更の意図はユーザーの指示で示されている場合に記す。
