# tools/shell.sh から読み込む。移動と補完で同じコンテストを参照する。
_atcoder_contest_dir() {
    local root="${_ATCODER_TOOLS%/tools}/src/contest" dir
    for dir in "$root"/[0-9][0-9][0-9][0-9]/*/; do
        dir=${dir%/}
        case ${dir##*/} in _*) continue ;; esac
        if [ -n "${1-}" ]; then
            [ "${dir##*/}" = "$1" ] || continue
        else
            case "$PWD/" in "$dir/"*) ;; *) continue ;; esac
        fi
        printf '%s\n' "$dir"
        return 0
    done
    return 1
}

q() {
    local dir task
    if [ "$#" -lt 1 ] || [ "$#" -gt 2 ] || [ -z "$1" ]; then
        echo '使い方: q <問題> | q <コンテスト> [問題]' >&2
        return 1
    fi
    if dir=$(_atcoder_contest_dir "$1"); then
        if [ "$#" -eq 1 ]; then
            cd -- "$dir"
            return
        fi
        task=$2
    elif [ "$#" -eq 1 ] && dir=$(_atcoder_contest_dir); then
        task=$1
    else
        echo "コンテストを特定できません: $1" >&2
        return 1
    fi
    case "$task" in
        ''|.*|*/*) echo "無効な問題名: $task" >&2; return 1 ;;
    esac
    if [ ! -d "$dir/$task" ]; then
        echo "問題が見つかりません: ${dir##*/}/$task" >&2
        return 1
    fi
    cd -- "$dir/$task"
}
