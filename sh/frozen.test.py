#!/usr/bin/env python3
"""Check sh/frozen.py against a scratch repository whose `release` branch holds a crate."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

FROZEN = Path(__file__).with_name("frozen.py").resolve()
MANIFEST = '[package]\nname = "frozen-probe"\nversion = "{}"\nedition = "2021"\nexclude = ["/bench"]\n\n[workspace]\n'


class FrozenTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name).resolve() / "repo"
        (self.repo / "sh").mkdir(parents=True)
        shutil.copy(FROZEN, self.repo / "sh" / "frozen.py")
        self.env = {
            **os.environ,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_AUTHOR_NAME": "test", "GIT_AUTHOR_EMAIL": "test@example.com",
            "GIT_COMMITTER_NAME": "test", "GIT_COMMITTER_EMAIL": "test@example.com",
        }
        self.git("init", "-q", "-b", "main")
        self.write("0.3.0", "pub fn f() {}\n")
        (self.repo / "probe" / "bench").mkdir()
        (self.repo / "probe" / "bench" / "run.rs").write_text("fn main() {}\n")
        self.git("add", ".")
        self.git("commit", "-q", "-m", "released")
        self.git("branch", "release")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True,
                              capture_output=True, text=True).stdout

    def write(self, version=None, lib=None):
        crate = self.repo / "probe"
        (crate / "src").mkdir(parents=True, exist_ok=True)
        if version is not None:
            (crate / "Cargo.toml").write_text(MANIFEST.format(version), newline="\n")
        if lib is not None:
            (crate / "src" / "lib.rs").write_text(lib, newline="\n")

    def frozen(self, ref="release"):
        return subprocess.run([sys.executable, "-I", "sh/frozen.py", ref, "probe"], cwd=self.repo, env=self.env,
                              capture_output=True, text=True)

    def assertPasses(self, ref="release"):
        result = self.frozen(ref)
        self.assertEqual(result.returncode, 0, result.stderr)

    def assertRefuses(self, pattern, ref="release"):
        result = self.frozen(ref)
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stderr, pattern)

    def test_unchanged_crate_passes(self):
        self.assertPasses()

    def test_change_under_the_released_version_fails_on_main_and_on_a_backport(self):
        self.write(lib="pub fn f() { /* changed */ }\n")
        self.assertRefuses(r"probe changes src/lib\.rs under 0\.3\.0, the version release holds")
        self.git("checkout", "-q", "-B", "backport", "release")
        self.write(lib="pub fn f() { /* backported */ }\n")
        self.git("commit", "-qam", "backport")
        self.assertRefuses(r"probe changes src/lib\.rs under 0\.3\.0")

    def test_the_manifest_counts_as_written(self):
        (self.repo / "probe" / "Cargo.toml").write_text(MANIFEST.format("0.3.0") + "# note\n", newline="\n")
        self.assertRefuses(r"probe changes Cargo\.toml under 0\.3\.0")

    def test_a_file_cargo_does_not_package_changes_freely(self):
        (self.repo / "probe" / "bench" / "run.rs").write_text("fn main() { /* changed */ }\n")
        self.assertPasses()

    def test_a_patch_bump_passes(self):
        self.write("0.3.1", "pub fn f() { /* changed */ }\n")
        self.assertPasses()

    def test_an_older_version_fails(self):
        self.write("0.2.9")
        self.assertRefuses(r"probe 0\.2\.9 is older than the 0\.3\.0 release holds")

    def test_a_crate_release_lacks_is_new(self):
        self.git("checkout", "-q", "--orphan", "empty")
        self.git("rm", "-rq", "--cached", "probe")
        self.git("commit", "-q", "--allow-empty", "-m", "empty")
        self.git("branch", "-f", "release", "empty")
        self.assertPasses()

    def test_a_workspace_member_compares_with_release_alone(self):
        # A member of the repository's workspace, which names it, with no lockfile of its own:
        # release's copy packages without the rest of the workspace.
        (self.repo / "Cargo.toml").write_text('[workspace]\nmembers = ["probe"]\nresolver = "3"\n', newline="\n")
        manifest = MANIFEST.format("0.3.0").replace("\n\n[workspace]\n", '\nworkspace = ".."\n')
        (self.repo / "probe" / "Cargo.toml").write_text(manifest, newline="\n")
        self.git("add", ".")
        self.git("commit", "-q", "-m", "member")
        self.git("branch", "-f", "release")
        self.assertPasses()
        self.write(lib="pub fn f() { /* changed */ }\n")
        self.assertRefuses(r"probe changes src/lib\.rs under 0\.3\.0")

    def test_a_moved_crate_compares_with_where_release_holds_it(self):
        (self.repo / "moved").mkdir()
        self.git("mv", "probe", "moved/probe")
        self.git("commit", "-q", "-m", "moved")
        result = subprocess.run([sys.executable, "-I", "sh/frozen.py", "release", "moved/probe"], cwd=self.repo,
                                env=self.env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.repo / "moved" / "probe" / "src" / "lib.rs").write_text("pub fn f() { /* changed */ }\n")
        result = subprocess.run([sys.executable, "-I", "sh/frozen.py", "release", "moved/probe"], cwd=self.repo,
                                env=self.env, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stderr, r"moved/probe changes src/lib\.rs under 0\.3\.0")

    def test_a_missing_release_fails(self):
        self.assertRefuses(r"origin/release names no commit", "origin/release")


if __name__ == "__main__":
    unittest.main()
