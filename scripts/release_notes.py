#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Generate GitHub release notes matching AGENTS.md section 3 (passmcp v0.0.5 layout)."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = "kyberlib-cli"


def _prev_tag(curr_tag: str) -> str:
    out = subprocess.run(
        ["git", "tag", "--sort=-v:refname"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    ).stdout.splitlines()
    for tag in out:
        if tag != curr_tag and tag.startswith("v"):
            return tag
    return ""


def _changelog_bullets(version: str) -> list[str]:
    lines = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8").splitlines()
    bullets: list[str] = []
    in_section = False
    for line in lines:
        if line.startswith(f"## [{version}]"):
            in_section = True
            continue
        if in_section and line.startswith("## ["):
            break
        if in_section and line.startswith("- "):
            clean = line[2:].replace("\u2014", "-").strip()
            bullets.append(f"* {clean}")
        elif in_section and bullets and line.startswith("  ") and line.strip():
            # A wrapped bullet continues on indented lines: join them so
            # the release notes never cut a highlight mid-sentence.
            more = line.strip().replace("\u2014", "-")
            bullets[-1] = f"{bullets[-1]} {more}"
    return bullets[:4]


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: release_notes.py <version> <sha256sums_path>", file=sys.stderr)
        return 1
    version = sys.argv[1]
    sums_path = Path(sys.argv[2])
    curr_tag = f"v{version}"
    prev_tag = _prev_tag(curr_tag)

    bullets = _changelog_bullets(version) or [
        f"* **In lockstep with kyberlib {version}**: Aligned release across the kyberlib ecosystem."
    ]
    sums = sums_path.read_text(encoding="utf-8").strip() if sums_path.is_file() else ""

    parts = [
        "## Highlights \u2b50\ufe0f",
        "",
        *bullets,
        "",
        "## What's Changed",
        "",
        f"* Lockstep release {version} for {REPO} by @sebastienrousseau",
        "",
        "## Checksums",
        "",
        "SHA-256 of every asset attached to this release:",
        "",
        "```text",
        sums,
        "```",
        "",
    ]
    if prev_tag:
        parts.append(
            f"**Full Changelog**: https://github.com/sebastienrousseau/{REPO}/compare/{prev_tag}...{curr_tag}"
        )
    else:
        parts.append(
            f"**Full Changelog**: https://github.com/sebastienrousseau/{REPO}/commits/{curr_tag}"
        )
    print("\n".join(parts).replace("\u2014", "-"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
