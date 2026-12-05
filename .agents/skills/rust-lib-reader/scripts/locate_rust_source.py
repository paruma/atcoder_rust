# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
import argparse
import os
import subprocess
import sys
from contextlib import suppress
from pathlib import Path


def find_std_lib_root() -> Path | None:
    """Rust の標準ライブラリのソースディレクトリを探す。"""
    # Use rustc to find the sysroot
    with suppress(OSError, subprocess.CalledProcessError):
        sysroot = subprocess.check_output(
            ["rustc", "--print", "sysroot"], text=True
        ).strip()
        base_path = Path(sysroot) / "lib/rustlib/src/rust/library"
        if base_path.exists():
            return base_path

    # Fallback to RUSTUP_HOME env var or default ~/.rustup
    rustup_home = (
        Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup")) / "toolchains"
    )
    if not rustup_home.exists():
        return None

    toolchains = os.listdir(rustup_home)
    if not toolchains:
        return None

    toolchains.sort()
    base_path = rustup_home / toolchains[0] / "lib/rustlib/src/rust/library"
    if base_path.exists():
        return base_path
    return None


def find_cargo_registries() -> list[str]:
    """~/.cargo/registry/src 以下のレジストリディレクトリ一覧を返す。"""
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    registry_src = cargo_home / "registry/src"
    if not registry_src.exists():
        return []

    return [
        str(registry_src / d)
        for d in os.listdir(registry_src)
        if os.path.isdir(registry_src / d)
    ]


def locate_crate(crate_name: str) -> str | None:
    # 1. Check standard library (core, alloc, std)
    if crate_name in ["core", "alloc", "std"]:
        root = find_std_lib_root()
        if root:
            crate_path = root / crate_name
            if crate_path.exists():
                return f"FOUND (std): {crate_path}"

    # 2. Check cargo registry
    registries = find_cargo_registries()
    for registry_path in registries:
        for entry in os.listdir(registry_path):
            # Matches crate name exactly or with version (e.g., "itertools" or "itertools-0.14.0")
            if entry == crate_name or entry.startswith(crate_name + "-"):
                crate_path = Path(registry_path) / entry
                return f"FOUND (crate): {crate_path}"

    return None


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Locate the base directory of a Rust crate (std or third-party)."
    )
    parser.add_argument(
        "crate_name", help="Name of the crate to locate (e.g., std, core, itertools)."
    )

    args = parser.parse_args()

    result = locate_crate(args.crate_name)
    if result:
        print(result)
    else:
        print(f"NOT FOUND: {args.crate_name}")
        sys.exit(1)


if __name__ == "__main__":
    main()
