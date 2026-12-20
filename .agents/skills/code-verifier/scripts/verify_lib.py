# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""mylib の指定モジュールを検証する。"""

import argparse
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path("src/mylib")


@dataclass(frozen=True)
class Target:
    source: Path
    module: str


def resolve_target(value: str) -> Target:
    """ファイル名またはモジュール名から整形対象とテストのフィルタを求める。"""
    if value.endswith(".rs") or "/" in value:
        source = Path(value)
    else:
        stem = ROOT.joinpath(*value.split("::"))
        source = (
            stem.with_suffix(".rs")
            if stem.with_suffix(".rs").is_file()
            else stem / "mod.rs"
        )

    try:
        relative = source.resolve().relative_to(ROOT.resolve())
    except ValueError:
        raise argparse.ArgumentTypeError(
            "src/mylib 内のファイルを指定してください"
        ) from None
    if relative.suffix != ".rs" or not source.is_file():
        raise argparse.ArgumentTypeError(f"対象が見つかりません {value}")

    module = (
        relative.parent
        if relative.name in ("mod.rs", "lib.rs")
        else relative.with_suffix("")
    )
    return Target(ROOT / relative, "::".join(module.parts))


def run(name: str, *cmd: str) -> str | None:
    """コマンドの出力を返す。失敗時は診断を表示して None を返す。"""
    try:
        result = subprocess.run(
            cmd,
            check=False,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
    except OSError as error:
        print(f"FAIL {name}  {error}")
        return None
    if result.returncode:
        print(f"FAIL {name}  {' '.join(cmd)}\n{result.stdout}")
        return None
    return result.stdout


def show_missing(source: Path, missed: set[int]) -> None:
    """未実行行と前後2行を、重なる範囲をまとめて表示する。"""
    lines = source.read_text().splitlines()
    previous = 0
    for line in sorted(missed):
        start = max(previous + 1, line - 2)
        if previous and start > previous + 1:
            print("  ...")
        for i in range(start, min(line + 2, len(lines)) + 1):
            marker = ">>" if i in missed else "  "
            print(f"{marker} {i:4}  {lines[i - 1]}")
            previous = i


def report_coverage(target: Target, report: Path) -> bool:
    """LCOV の対象モジュールと子モジュールの行カバレッジを表示し、計測できたかを返す。"""
    directory = ROOT.joinpath(*target.module.split("::")).absolute()
    found = False
    for record in report.read_text().split("end_of_record"):
        filename = re.search(r"^SF:(.+)$", record, re.MULTILINE)
        if not filename:
            continue
        source = Path(filename[1]).absolute()
        if source != target.source.absolute() and not source.is_relative_to(directory):
            continue
        total = re.search(r"^LF:(\d+)", record, re.MULTILINE)
        hit = re.search(r"^LH:(\d+)", record, re.MULTILINE)
        if not total or not hit or int(total[1]) == 0:
            continue
        found = True
        # DA の行数と LLVM の集計値が異なるため、割合には LH と LF を使う。
        pct = 100 * int(hit[1]) / int(total[1])
        status = "PASS" if hit[1] == total[1] else "WARN"
        print(f"{status} Coverage  {source.relative_to(Path.cwd())}  {pct:.2f}%")
        if status == "WARN":
            missed = re.findall(r"^DA:(\d+),0(?:,|$)", record, re.MULTILINE)
            show_missing(source, set(map(int, missed)))
    if not found:
        print(f"FAIL Coverage  {target.source} の計測結果がありません")
    return found


def test_module(target: Target, coverage: bool) -> bool:
    """対象のテストを一度実行し、失敗時とテストが0件のときは False を返す。"""
    with TemporaryDirectory() as tmp:
        report = Path(tmp) / "coverage.info"
        command = (
            ["llvm-cov", "test", "--lcov", "--output-path", str(report)]
            if coverage
            else ["test"]
        )
        filters = [target.module + "::"] if target.module else []
        output = run(
            "Test",
            "cargo",
            *command,
            "-p",
            "mylib",
            "--lib",
            *filters,
            "--",
            "--include-ignored",
        )
        if output is None:
            if coverage:
                print("SKIP Coverage")
            return False
        passed = re.search(r"test result: ok\. (\d+) passed", output)
        if not passed or int(passed[1]) == 0:
            print(f"FAIL Test  {target.source} のテスト成功を確認できません\n{output}")
            return False
        print(f"PASS Test  {passed[1]} 件")
        if coverage and not report.is_file():
            print("FAIL Coverage  LCOV ファイルがありません")
            return False
        return not coverage or report_coverage(target, report)


def main() -> int:
    """変更に応じた検査を実行し、失敗があれば終了コード 1 を返す。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "target",
        type=resolve_target,
        help="src/mylib 以下の .rs ファイルまたは math::acl_modint などのモジュール名",
    )
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument(
        "--skip-cov", action="store_true", help="カバレッジ計測だけを省く"
    )
    modes.add_argument(
        "--docs-only",
        action="store_true",
        help="整形、対象のドキュメントテスト、rustdoc の警告検査だけを行う",
    )
    args = parser.parse_args()
    target: Target = args.target
    print(f"対象 {target.source}", flush=True)

    fmt = ["rustfmt", "--edition", "2024", "--config", "skip_children=true"]
    if run("Format", *fmt, str(target.source)) is None:
        return 1
    print("PASS Format", flush=True)

    if args.skip_cov or args.docs_only:
        print("SKIP Coverage")
    if args.docs_only:
        print("SKIP Test, Clippy, Snippet Linter")
    ok = args.docs_only or test_module(target, not args.skip_cov)

    doc_filter = [str(target.source)] if args.docs_only else []
    docs = run("Doc Test", "cargo", "test", "--doc", "-p", "mylib", "--", *doc_filter)
    if docs is None:
        ok = False
    else:
        summaries = re.findall(
            r"test result: ok\. (\d+) passed; \d+ failed; (\d+) ignored", docs
        )
        passed = sum(int(n) for n, _ in summaries)
        ignored = sum(int(n) for _, n in summaries)
        print(
            f"{'PASS' if passed else 'SKIP'} Doc Test  {passed} 件成功、{ignored} 件無視"
        )

    checks = [("Doc Lint", ["cargo", "rustdoc", "-p", "mylib", "--", "-D", "warnings"])]
    if not args.docs_only:
        clippy = [
            "cargo",
            "clippy",
            "-p",
            "mylib",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]
        checks.append(("Clippy", clippy))
        checks.append(("Snippet Linter", ["cargo", "run", "--bin", "snippet_linter"]))
    for name, command in checks:
        if run(name, *command) is None:
            ok = False
        else:
            print(f"PASS {name}", flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
