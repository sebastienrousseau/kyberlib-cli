#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Offline tests for release_notes.py: the GitHub API is stubbed."""

from __future__ import annotations

import hashlib
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release_notes as rn

BASE = f"repos/{rn.OWNER}/{rn.REPO}"
API: dict[str, dict[str, Any]] = {
    f"{BASE}/pulls/4": {
        "title": "chore(deps): Bump x",
        "user": {"login": "dependabot[bot]"},
        "html_url": "https://github.com/o/r/pull/4",
    },
    f"{BASE}/pulls/9": {
        "title": "r 0.0.26",
        "user": {"login": "sebastienrousseau"},
        "html_url": "https://github.com/o/r/pull/9",
    },
    f"{BASE}/commits/c3": {
        "author": None,
        "commit": {"author": {"name": "Seb"}},
        "html_url": "https://github.com/o/r/commit/c3",
    },
}


class ChangesTest(unittest.TestCase):
    def test_pr_squash_merge_and_plain_commit(self) -> None:
        commits = [
            ("c1", "Merge pull request #4 from o/dependabot/x"),
            ("c2", "r 0.0.26 (#9)"),
            ("c3", "fix: a direct commit"),
            ("c4", "chore: follow-up (#9)"),
        ]
        self.assertEqual(
            rn._changes(commits, API.__getitem__),
            [
                "* chore(deps): Bump x by @dependabot[bot] in https://github.com/o/r/pull/4",
                "* r 0.0.26 by @sebastienrousseau in https://github.com/o/r/pull/9",
                "* fix: a direct commit by @Seb in https://github.com/o/r/commit/c3",
            ],
        )

    def test_pr_number(self) -> None:
        self.assertEqual(rn._pr_number("feat: x (#12)"), "12")
        self.assertEqual(rn._pr_number("Merge pull request #7 from a/b"), "7")
        self.assertEqual(rn._pr_number("fix: issue #7 in text"), "")

    def test_api_failure_stops(self) -> None:
        def broken(path: str) -> dict[str, Any]:
            raise SystemExit("release_notes: gh api failed")

        with self.assertRaises(SystemExit):
            rn._changes([("c2", "r (#9)")], broken)


class PrevTagTest(unittest.TestCase):
    def test_ignores_tags_after_head(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            run = [
                "git",
                "-C",
                tmp,
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "tag.gpgSign=false",
                "-c",
                "commit.gpgSign=false",
            ]
            subprocess.run([*run[:3], "init", "-q"], check=True)
            for tag in ("v0.0.25", "v0.0.26", "v0.0.27"):
                subprocess.run([*run, "commit", "-q", "--allow-empty", "-m", tag], check=True)
                subprocess.run([*run, "tag", tag], check=True)
            subprocess.run([*run, "checkout", "-q", "v0.0.25"], check=True)
            old_root, rn.ROOT = rn.ROOT, root
            try:
                self.assertEqual(rn._prev_tag("v0.0.25"), "")
                subprocess.run([*run, "checkout", "-q", "v0.0.26"], check=True)
                self.assertEqual(rn._prev_tag("v0.0.26"), "v0.0.25")
            finally:
                rn.ROOT = old_root


class ChecksumsTest(unittest.TestCase):
    def test_lists_sha256sums_itself(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            sums = Path(tmp) / "SHA256SUMS"
            sums.write_text(f"{'a' * 64}  r-v0.0.26.tar.gz\n", encoding="utf-8")
            own = hashlib.sha256(sums.read_bytes()).hexdigest()
            expected = f"{'a' * 64}  r-v0.0.26.tar.gz\n{own}  SHA256SUMS"
            self.assertEqual(rn._checksums(sums), expected)

    def test_missing_file_stops(self) -> None:
        with self.assertRaises(SystemExit):
            rn._checksums(Path("/nonexistent/SHA256SUMS"))


if __name__ == "__main__":
    unittest.main()
