#!/bin/sh
# リポジトリ直下で sh tools/test_snippet.sh を実行する。
set -eu

script=$PWD/tools/snippet.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
mkdir .vscode
out=.vscode/cargo_snippet.code-snippets
echo original > original
cp original "$out"

cat > cargo <<'STUB'
#!/bin/sh
printf '%s' "$json"
exit "$status"
STUB
chmod +x cargo
export PATH="$tmp:$PATH" json status

valid='{"example":{"prefix":"example","body":["fn main() {}"]}}'
for json in "$valid" '' '{}' '[' '[]' '{"example":{}}'; do
    status=0
    if [ "$json" = "$valid" ]; then status=42; fi
    if sh "$script" 2>err; then
        echo "生成失敗を検出できませんでした (status=$status, json=$json)" >&2
        exit 1
    fi
    cmp original "$out"
done

json=$valid
status=0
sh "$script"
python3 -c '
import json, sys
with open(sys.argv[1]) as f:
    if json.load(f) != {"example": {"scope": "rust", "prefix": "example", "body": ["fn main() {}"]}}:
        sys.exit("生成結果が期待値と一致しません")
' "$out"
