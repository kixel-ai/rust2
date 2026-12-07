#!/usr/bin/env python3
"""Check sh/promotion.py against merge groups built in a scratch repository."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PROMOTION = Path(__file__).with_name("promotion.py").resolve()


class PromotionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name).resolve()
        (self.repo / "sh").mkdir()
        shutil.copy(PROMOTION, self.repo / "sh" / "promotion.py")
        self.env = {
            "PATH": os.environ["PATH"],
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_AUTHOR_NAME": "test", "GIT_AUTHOR_EMAIL": "test@example.com",
            "GIT_COMMITTER_NAME": "test", "GIT_COMMITTER_EMAIL": "test@example.com",
        }
        self.git("init", "-q", "-b", "main")
        self.base = self.commit({"a": "1\n", "b": "1\n"})
        self.git("branch", "release")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def commit(self, files):
        for path, text in files.items():
            (self.repo / path).write_text(text)
        self.git("add", ".")
        self.git("commit", "-q", "-m", "change")
        return self.git("rev-parse", "HEAD")

    def publish(self):
        """Point origin/main at main, as a checkout of the whole repository has it."""
        self.git("update-ref", "refs/remotes/origin/main", "main")

    def promote(self, sha, release="release"):
        """The commit sh/cut.py builds: sha's tree atop release, with sha as its second parent."""
        return self.git("commit-tree", f"{sha}^{{tree}}", "-p", release, "-p", sha,
                        "-m", f"chore(release): promote main at {sha[:12]}")

    def group(self, head, release="release"):
        """Check out the merge commit the queue makes of the PR head atop release."""
        self.git("checkout", "-q", "--detach", release)
        self.git("merge", "-q", "--no-ff", "-m", "merge", head)

    def check(self):
        return subprocess.run([sys.executable, "-I", "sh/promotion.py"], cwd=self.repo, env=self.env,
                              capture_output=True, text=True)

    def backport(self, files):
        """Land a change on release after the base, as a backport does."""
        self.git("checkout", "-q", "release")
        self.commit(files)
        self.git("checkout", "-q", "main")

    def test_clean_promotion_passes(self):
        sha = self.commit({"a": "2\n"})
        self.publish()
        self.group(self.promote(sha))
        out = self.check()
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_raced_backport_fails_listing_paths(self):
        # Neither main since the cut's base nor the promotion touches b, so a later change
        # to b on release merges cleanly into a tree that is not main's.
        sha = self.commit({"a": "2\n"})
        self.publish()
        promotion = self.promote(sha)
        self.backport({"b": "backport\n"})
        self.group(promotion)
        self.assertEqual(self.git("show", "HEAD:b"), "backport")
        out = self.check()
        self.assertEqual(out.returncode, 1)
        self.assertIn("\n  b\n", out.stderr)
        self.assertNotIn("\n  a\n", out.stderr)
        self.assertIn(f"promote/{sha}", out.stderr)
        self.assertIn(f"just cut {sha}", out.stderr)

    def test_judged_against_the_cut_not_main_tip(self):
        sha = self.commit({"a": "2\n"})
        self.group(self.promote(sha))
        merged = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        self.commit({"a": "3\n"})
        self.publish()
        self.git("checkout", "-q", "--detach", merged)
        out = self.check()
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_cherry_pick_backport_passes(self):
        fix = self.commit({"a": "2\n"})
        self.publish()
        self.git("checkout", "-q", "-b", "backport", "release")
        self.git("cherry-pick", "-x", fix)
        self.group("backport")
        out = self.check()
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_other_heads_pass(self):
        # A plain commit, and a promotion of a commit that is not on main, are no promotion
        # to check, even where the merge changed a path.
        self.publish()
        self.assertEqual(self.check().returncode, 0)
        self.git("checkout", "-q", "-b", "side")
        stray = self.commit({"a": "side\n"})
        promotion = self.promote(stray)
        self.backport({"b": "backport\n"})
        self.group(promotion)
        self.assertNotEqual(self.git("rev-parse", "HEAD^{tree}"), self.git("rev-parse", f"{stray}^{{tree}}"))
        out = self.check()
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_missing_origin_main_fails(self):
        sha = self.commit({"a": "2\n"})
        self.group(self.promote(sha))
        out = self.check()
        self.assertEqual(out.returncode, 1)
        self.assertIn("origin/main is missing", out.stderr)


if __name__ == "__main__":
    unittest.main()
