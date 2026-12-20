# completion.zsh
# `tools/shell.sh` が読み込む zsh 補完定義。

_atcoder_rs_suffixes() {
    local -a rs_files suffixes
    rs_files=( *.rs(N) )
    suffixes=( ${rs_files%.rs} )
    _describe 'rs suffix' suffixes
}

_ojt() {
    _arguments \
        '-f[浮動小数点許容誤差 1e-6 を設定]' \
        '-r[リリースビルドを使用する]' \
        '-b[バイナリ名サフィックス（振り返り実装用）]:suffix:_atcoder_rs_suffixes'
}

_exe_completion() {
    _arguments \
        '-r[リリースビルドを使用する]' \
        '-b[バイナリ名サフィックス（振り返り実装用）]:suffix:_atcoder_rs_suffixes'
}

compdef _ojt ojt
compdef _exe_completion exe

_atcoder_q() {
    local dir
    local -a contests tasks
    local -i ret=1
    if (( CURRENT == 2 )); then
        contests=( ${_ATCODER_TOOLS%/tools}/src/contest/[0-9][0-9][0-9][0-9]/[^_]*(N/:t) )
        _describe 'コンテスト' contests && ret=0
        dir=$(_atcoder_contest_dir) || return ret
    elif (( CURRENT == 3 )); then
        dir=$(_atcoder_contest_dir "$words[2]") || return 1
    else
        return 1
    fi
    tasks=( "$dir"/*(N/:t) )
    _describe '問題' tasks && ret=0
    return ret
}

compdef _atcoder_q q
