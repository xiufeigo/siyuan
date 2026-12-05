#!/usr/bin/env python3
"""核对 clients/rune/Cargo.toml 里的 Rune rev 和 patch 名单。"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXPECTED_PATCHES = [
    "accesskit_atspi_common",
    "accesskit_macos",
    "accesskit_unix",
    "accesskit_windows",
    "naga",
    "parley_engine",
    "sctk-adwaita",
    "wgpu-hal",
    "winit",
]
REV = re.compile(r'git = "https://github.com/anomalyco/rune", rev = "([0-9a-f]{40})"')


def code_of(line: str) -> str:
    if "#" in line:
        line = line.split("#", 1)[0]
    return line.strip()


def main() -> None:
    lines = (ROOT / "Cargo.toml").read_text(encoding="utf-8").splitlines()
    dep_lines: list[str] = []
    patch_lines: list[str] = []
    in_patch = False
    saw_patch = False
    for line in lines:
        code = code_of(line)
        if code == "[patch.crates-io]":
            in_patch = True
            saw_patch = True
            continue
        if code.startswith("[") and code.endswith("]"):
            in_patch = False
        if in_patch:
            if code:
                patch_lines.append(code)
        else:
            dep_lines.append(code)
    if not saw_patch:
        sys.exit("missing [patch.crates-io]")
    dep = REV.search("\n".join(dep_lines))
    if dep is None:
        sys.exit("workspace rune rev missing")
    rev = dep.group(1)
    names = []
    for line in patch_lines:
        name, _, rest = line.partition("=")
        found = REV.search(rest)
        if found is None:
            sys.exit(f"patch line is not a rune rev: {line}")
        if found.group(1) != rev:
            sys.exit(f"{name.strip()} rev {found.group(1)} != {rev}")
        names.append(name.strip())
    if sorted(names) != EXPECTED_PATCHES:
        sys.exit(f"patches {names} != {EXPECTED_PATCHES}")
    lock_text = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    if rev not in lock_text:
        sys.exit("Cargo.lock does not contain the rune rev")
    if "--print-rev" in sys.argv:
        print(rev)


if __name__ == "__main__":
    main()
