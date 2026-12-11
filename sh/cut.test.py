#!/usr/bin/env python3
"""Check sh/cut.py's preview and refusals against a scratch origin with main and release."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CUT = Path(__file__).with_name("cut.py").resolve()


class CutTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name).resolve()
        self.origin, self.repo = root / "origin.git", root / "repo"
        self.env = {
            "PATH": os.environ["PATH"],
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_AUTHOR_NAME": "test", "GIT_AUTHOR_EMAIL": "test@example.com",
            "GIT_COMMITTER_NAME": "test", "GIT_COMMITTER_EMAIL": "test@example.com",
        }
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(self.origin)], check=True, env=self.env)
        subprocess.run(["git", "clone", "-q", str(self.origin), str(self.repo)], check=True, env=self.env,
                       capture_output=True)
        self.git("checkout", "-q", "-b", "main")
        self.released = self.commit(std={"c": "0.1.0", "go": "1.0.0"}, rust2_std="0.1.5", kla="0.3.0")
        self.git("push", "-q", "origin", "main", "main:release")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(self, std=None, rust2_std=None, kla=None):
        """Commit the given versions; None leaves a file as it is."""
        files = {}
        if std is not None:
            files["ffi/release/std.json"] = json.dumps(std)
        if rust2_std is not None:
            files["ffi/std/Cargo.toml"] = f'[package]\nname = "rust2-std"\nversion = "{rust2_std}"\n'
        if kla is not None:
            files["kla/Cargo.toml"] = f'[package]\nname = "kla"\nversion = "{kla}"\n'
        for path, text in files.items():
            (self.repo / path).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / path).write_text(text)
        self.git("add", ".")
        self.git("commit", "-q", "--allow-empty", "-m", "change")
        return self.git("rev-parse", "HEAD")

    def cut(self, *args, env=None):
        return subprocess.run([sys.executable, "-I", str(CUT), "--dry-run", *args], cwd=self.repo,
                              env={**self.env, **(env or {})}, capture_output=True, text=True)

    def test_a_moved_crate_keeps_its_versions(self):
        (self.repo / "ffi" / "runtime").mkdir(parents=True)
        self.git("mv", "ffi/std", "ffi/runtime/std")
        self.git("commit", "-q", "-m", "moved")
        self.git("push", "-q", "origin", "main:release", "--force")
        self.git("mv", "ffi/runtime/std", "ffi/std")
        self.commit(rust2_std="0.1.6")
        self.git("push", "-q", "origin", "main", "--force")
        out = self.cut()
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("| rust2-std | 0.1.5 | 0.1.6 |  |", out.stdout)

    def test_lists_changed_versions(self):
        self.commit(std={"c": "0.1.1", "go": "2.0.0", "web": "0.2.0"}, kla="0.4.0")
        sha = self.commit(rust2_std="0.2.0")
        self.git("push", "-q", "origin", "main")
        out = self.cut()
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn(f"promote main at {sha[:12]}", out.stdout)
        self.assertIn("| std package c | 0.1.0 | 0.1.1 |  |", out.stdout)
        self.assertIn("| std package go | 1.0.0 | 2.0.0 | new ABI line |", out.stdout)
        self.assertIn("| std package web | none | 0.2.0 | new |", out.stdout)
        self.assertIn("| rust2-std | 0.1.5 | 0.2.0 | new ABI line |", out.stdout)
        self.assertIn("| kla | 0.3.0 | 0.4.0 | breaking |", out.stdout)

    def test_pinned_commit_and_no_changes(self):
        pinned = self.commit()
        self.commit(rust2_std="0.1.6")
        self.git("push", "-q", "origin", "main")
        out = self.cut(pinned[:10])
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn(f"main at {pinned} into", out.stdout)
        self.assertIn("No package version changes.", out.stdout)

    def test_refuses_an_older_version(self):
        self.git("checkout", "-q", "-b", "backport", "origin/release")
        self.commit(rust2_std="0.1.6")
        self.git("push", "-q", "origin", "backport:release")
        self.git("checkout", "-q", "main")
        self.commit(kla="0.3.1")
        self.git("push", "-q", "origin", "main")
        out = self.cut()
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("rust2-std 0.1.5 is older than the 0.1.6 release holds", out.stderr)

    def test_a_promotion_after_a_backport_holds_mains_tree(self):
        # The backport and main each bump rust2-std's version line, which a plain merge conflicts on.
        self.git("checkout", "-q", "-b", "backport", "origin/release")
        self.commit(rust2_std="0.1.6")
        self.git("push", "-q", "origin", "backport:release")
        self.git("checkout", "-q", "main")
        sha = self.commit(rust2_std="0.1.7")
        self.git("push", "-q", "origin", "main")
        out = self.cut()
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("| rust2-std | 0.1.6 | 0.1.7 |  |", out.stdout)
        promotion = out.stderr.split()[-3]
        self.assertEqual(self.git("rev-parse", f"{promotion}^{{tree}}"), self.git("rev-parse", f"{sha}^{{tree}}"))
        self.assertEqual(self.git("rev-parse", f"{promotion}^1", f"{promotion}^2").split(),
                         [self.git("rev-parse", "origin/release"), sha])
        # A rerun, as after a failed `gh pr create`, builds the commit it already pushed.
        later = {"GIT_AUTHOR_DATE": "2030-01-01T00:00:00Z", "GIT_COMMITTER_DATE": "2030-01-01T00:00:00Z"}
        self.assertEqual(self.cut(env=later).stderr.split()[-3], promotion)

    def test_refuses_a_commit_off_main(self):
        self.git("checkout", "-q", "-b", "topic")
        sha = self.commit(kla="0.3.1")
        self.git("push", "-q", "origin", "topic")
        out = self.cut(sha)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("is not on main", out.stderr)

    def test_refuses_what_release_holds(self):
        out = self.cut(self.released)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("release already holds", out.stderr)

    def test_refuses_an_unparsed_version(self):
        self.commit(rust2_std="0.2.0-rc.1")
        self.git("push", "-q", "origin", "main")
        out = self.cut()
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("rust2-std 0.2.0-rc.1 is not MAJOR.MINOR.PATCH", out.stderr)

    def test_fails_without_release(self):
        self.git("push", "-q", "origin", ":release")
        self.commit(kla="0.3.1")
        self.git("push", "-q", "origin", "main")
        out = self.cut()
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("error: git fetch", out.stderr)


if __name__ == "__main__":
    unittest.main()
