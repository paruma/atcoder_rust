#!/bin/bash

# AtCoder 開発補助ツール
#
# リポジトリルートで `source tools/shell.sh` を実行すると、oj test (ojt) や
# oj submit (ojs)、ビルド・実行 (exe) などのコマンドが現在のシェルで利用可能になります。
# ロジックの実体は atcoder_tool.py に集約されています。

_ATCODER_TOOLS="$(git rev-parse --show-toplevel)/tools"

PYTHONSTARTUP="${_ATCODER_TOOLS}/calc.py"
export PYTHONSTARTUP

export RUST_BACKTRACE=1

ojt() { python3 "${_ATCODER_TOOLS}/atcoder_tool.py" test "$@"; }
ojs() { python3 "${_ATCODER_TOOLS}/atcoder_tool.py" submit "$@"; }
exe() { python3 "${_ATCODER_TOOLS}/atcoder_tool.py" exe "$@"; }
source "${_ATCODER_TOOLS}/q.sh"

if [ -n "$ZSH_VERSION" ]; then
    source "${_ATCODER_TOOLS}/completion.zsh"
fi

# あらかじめライブラリをビルドしておいて、ビルド時間を短縮させる
(cargo build -p atcoder_rust_2026 2>/dev/null &)
(cargo build -p atcoder_rust_2026 --release 2>/dev/null &)
