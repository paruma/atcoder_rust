#!/bin/sh
set -eu

out=.vscode/cargo_snippet.code-snippets
tmp=$(mktemp -d "$out.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

cargo snippet -t vscode src/mylib > "$tmp/raw"
python3 -c '
import json, sys

snippets = json.load(sys.stdin)
if not isinstance(snippets, dict) or not snippets:
    sys.exit("スニペットがありません")
for name, item in snippets.items():
    if not isinstance(item, dict) or not item.get("prefix") or not item.get("body"):
        sys.exit(f"不正なスニペットです {name}")
    snippets[name] = {"scope": "rust", **item}
json.dump(snippets, sys.stdout, ensure_ascii=False, indent=2)
print()
' < "$tmp/raw" > "$tmp/result"
mv "$tmp/result" "$out"
