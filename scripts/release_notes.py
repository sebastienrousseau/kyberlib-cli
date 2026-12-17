#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Generate GitHub release notes matching AGENTS.md section 3 (passmcp v0.0.5 layout).

What's Changed lists every first-parent commit since the previous tag:
the pull request it merged (title, author and URL from the GitHub API,
through `gh api`), or the commit itself when no pull request is named.
Checksums lists every asset, SHA256SUMS included. Needs GH_TOKEN.
"""

from __future__ import annotations

import hashlib
import json
import re
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
OWNER = "sebastienrousseau"
REPO = "kyberlib-cli"
PR_REF = re.compile(r"\(#(\d+)\)$|^Merge pull request #(\d+) ")

Json = dict[str, Any]
Api = Callable[[str], Json]


def _git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout


def _gh_api(path: str) -> Json:
    out = subprocess.run(["gh", "api", path], cwd=ROOT, capture_output=True, text=True, check=False)
    if out.returncode != 0:
        raise SystemExit(f"release_notes: gh api {path} failed: {out.stderr.strip()}")
    data: Json = json.loads(out.stdout)
    return data


def _prev_tag(curr_tag: str) -> str:
    # Only tags in HEAD's history: a later tag is never the previous one.
    for tag in _git("tag", "--merged", "HEAD", "--sort=-v:refname").splitlines():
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
            clean = line[2:].replace("—", "-").strip()
            bullets.append(f"* {clean}")
        elif in_section and bullets and line.startswith("  ") and line.strip():
            # A wrapped bullet continues on indented lines: join them so
            # the release notes never cut a highlight mid-sentence.
            more = line.strip().replace("—", "-")
            bullets[-1] = f"{bullets[-1]} {more}"
    return bullets[:4]


def _commits(prev_tag: str) -> list[tuple[str, str]]:
    """(sha, subject) of each first-parent commit since prev_tag, oldest first."""
    rng = f"{prev_tag}..HEAD" if prev_tag else "HEAD"
    log = _git("log", "--first-parent", "--reverse", "--format=%H%x09%s", rng)
    commits: list[tuple[str, str]] = []
    for line in log.splitlines():
        if line:
            sha, subject = line.split("\t", 1)
            commits.append((sha, subject))
    return commits


def _pr_number(subject: str) -> str:
    match = PR_REF.search(subject)
    return (match.group(1) or match.group(2)) if match else ""


def _changes(commits: list[tuple[str, str]], api: Api) -> list[str]:
    base = f"repos/{OWNER}/{REPO}"
    lines: list[str] = []
    seen: set[str] = set()
    for sha, subject in commits:
        number = _pr_number(subject)
        if number in seen:
            continue
        if number:
            seen.add(number)
            pr = api(f"{base}/pulls/{number}")
            lines.append(f"* {pr['title']} by @{pr['user']['login']} in {pr['html_url']}")
            continue
        commit = api(f"{base}/commits/{sha}")
        login = (commit.get("author") or {}).get("login") or commit["commit"]["author"]["name"]
        lines.append(f"* {subject} by @{login} in {commit['html_url']}")
    return lines


def _checksums(sums_path: Path) -> str:
    """Every asset's hash: the archives from SHA256SUMS, then SHA256SUMS itself."""
    if not sums_path.is_file():
        raise SystemExit(f"release_notes: {sums_path} not found")
    sums = sums_path.read_text(encoding="utf-8").strip()
    own = hashlib.sha256(sums_path.read_bytes()).hexdigest()
    return f"{sums}\n{own}  {sums_path.name}"


def render(version: str, sums_path: Path, api: Api = _gh_api) -> str:
    curr_tag = f"v{version}"
    prev_tag = _prev_tag(curr_tag)
    bullets = _changelog_bullets(version) or [
        f"* **In lockstep with kyberlib {version}**: Aligned release across the kyberlib ecosystem."
    ]
    changes = _changes(_commits(prev_tag), api)
    if prev_tag:
        full = f"https://github.com/{OWNER}/{REPO}/compare/{prev_tag}...{curr_tag}"
    else:
        full = f"https://github.com/{OWNER}/{REPO}/commits/{curr_tag}"
    parts = [
        "## Highlights ⭐️",
        "",
        *bullets,
        "",
        "## What's Changed",
        "",
        *changes,
        "",
        "## Checksums",
        "",
        "SHA-256 of every asset attached to this release:",
        "",
        "```text",
        _checksums(sums_path),
        "```",
        "",
        f"**Full Changelog**: {full}",
    ]
    return "\n".join(parts).replace("—", "-")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: release_notes.py <version> <sha256sums_path>", file=sys.stderr)
        return 1
    print(render(sys.argv[1], Path(sys.argv[2])))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
