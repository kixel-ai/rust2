#!/usr/bin/env python3
"""Check sh/dispatch.sh's selection against real diffs in a scratch repository."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

DISPATCH = Path(__file__).with_name("dispatch.sh").resolve()
EVERYTHING = ["lint", "quest", "sh", "package", "release", "kla", "driver", "ffi", "go", "ts", "lean"]
# A shared input runs everything but go and lean, which only the nightly's gate job and
# their own diff select.
SHARED = [m for m in EVERYTHING if m not in ("go", "lean")]


class SelectTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name).resolve()
        (self.repo / "sh").mkdir()
        shutil.copy(DISPATCH, self.repo / "sh" / "dispatch.sh")
        # The nightly workspace's members, which dispatch reads from the root manifest.
        shutil.copy(DISPATCH.parent.parent / "Cargo.toml", self.repo / "Cargo.toml")
        self.env = {
            "PATH": os.environ["PATH"],
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
        }
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "test")
        self.git("config", "user.email", "test@example.com")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def git(self, *args):
        return subprocess.run(
            ["git", *args], cwd=self.repo, env=self.env, text=True, capture_output=True, check=True
        ).stdout.strip()

    def change(self, *paths):
        """Modify each of `paths`, which the base holds, committing it there first if new."""
        new = [path for path in paths if not (self.repo / path).exists()]
        if new:
            self.add(*new)
            self.git("add", *new)
            self.git("commit", "-qm", "base")
            self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        for path in paths:
            file = self.repo / path
            file.write_text(file.read_text() + "\n")

    def reset(self):
        """Undo every change since the last commit."""
        self.git("checkout", "-q", "--", ".")
        self.git("clean", "-fdq")

    def add(self, *paths):
        """Add each of `paths`, untracked."""
        for path in paths:
            file = self.repo / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text("added\n")

    def commit(self, *paths):
        for path in paths:
            file = self.repo / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(file.read_text() + "\n" if file.exists() else "changed\n")
        self.git("add", ".")
        self.git("commit", "-qm", "change")
        return self.git("rev-parse", "HEAD")

    def query(self, *base):
        return subprocess.run(
            ["bash", "sh/dispatch.sh", "ci", *base, "--query"],
            cwd=self.repo,
            env=self.env,
            text=True,
            capture_output=True,
        )

    def select(self, *base):
        result = self.query(*base)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.split()

    def test_projects_select_themselves_and_the_lints(self):
        for paths, expected in (
            (["ts/src/lib.rs"], ["lint", "quest", "ts"]),
            (["ts/src/lower/mod.rs", "bench/generation/README.md"], ["lint", "quest", "ts"]),
            (["ffi/src/lib.rs"], ["lint", "quest", "ffi"]),
            (["go/src/lib.rs"], ["lint", "quest", "go"]),
            (["kla/src/lib.rs"], ["lint", "quest", "kla"]),
            (["release/src/main.rs"], ["lint", "quest", "release"]),
            (["ts/fixtures/codec/src/lib.rs"], ["lint", "quest", "ts"]),
            (["quest/m0/example.md"], ["lint", "quest"]),
            (["sh/dispatch.test.py"], ["lint", "quest", "sh"]),
            (["sh/coverage.test.py"], ["lint", "quest", "sh"]),
            # Cargo fingerprints ffi's package files, including the binding release module's inputs.
            (["ffi/release/package.py"], ["lint", "quest", "package", "ffi"]),
            (["ffi/release/README.md"], ["lint", "quest", "package", "ffi"]),
            (["ffi/FACADE.md"], ["lint", "quest", "ffi"]),
            (["ts/src/lib.rs", "ffi/src/lib.rs"], ["lint", "quest", "ffi", "ts"]),
        ):
            with self.subTest(paths=paths):
                self.change(*paths)
                self.assertEqual(self.select(), expected)
                self.reset()

    def test_the_driver_selects_its_dependents(self):
        self.change("driver/src/lib.rs")
        self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "ts"])

    def test_rust2_lean_selects_its_comparisons(self):
        self.change("driver/lean/compare/Ranked.lean")
        self.assertEqual(self.select(), ["lint", "quest", "driver", "lean"])

    def test_private_driver_sources_skip_unrelated_consumers(self):
        for path, own in (
            ("driver/lean/src/structure.rs", ["lean"]),
            ("driver/pub/src/report.rs", []),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", "driver", *own])
                self.change("driver/src/lib.rs")
                self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "ts", *own])
                self.reset()

    def test_cargo_discovery_paths_select_the_nightly_workspace(self):
        # Cargo loads every member's manifest and looks for its targets and README.
        for path, own in (
            ("driver/pub/Cargo.toml", []),
            ("ts/fixtures/lang/args/Cargo.toml", []),
            ("go/fixtures/ints/Cargo.toml", ["go"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), sorted(["lint", "quest", "driver", "ffi", "ts"] + own, key=EVERYTHING.index))
                self.reset()
        for path, own in (
            ("driver/pub/src/lib.rs", []),
            ("driver/pub/src/main.rs", []),
            ("driver/pub/src/bin/tool.rs", []),
            ("driver/pub/tests/audit.rs", []),
            ("driver/pub/README.md", []),
            ("ffi/tests/new.rs", []),
            ("ts/fixtures/lang/args/src/lib.rs", []),
            ("go/fixtures/ints/examples/main.rs", ["go"]),
        ):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), sorted(["lint", "quest", "driver", "ffi", "ts"] + own, key=EVERYTHING.index))
                self.reset()

    def test_a_standalone_workspace_beside_the_members_selects_only_its_module(self):
        # A crate in a workspace of its own, such as a fixture with its own lockfile, is no
        # member: cargo never reads it for the others.
        for root in ("ts/fixtures/bindgen", "driver/lean/tests/fixture"):
            (self.repo / root).mkdir(parents=True)
            (self.repo / root / "Cargo.toml").write_text("[package]\n\n[workspace]\n")
        self.commit("driver/lean/tests/fixture/dep/Cargo.toml")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        for path, expected in (
            ("ts/fixtures/bindgen/Cargo.toml", ["lint", "quest", "ts"]),
            ("driver/lean/tests/fixture/Cargo.toml", ["lint", "quest", "driver", "lean"]),
            # A path dependency within it is its member, not the root's.
            ("driver/lean/tests/fixture/dep/Cargo.toml", ["lint", "quest", "driver", "lean"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), expected)
                self.reset()
        for path, expected in (
            ("ts/fixtures/bindgen/src/main.rs", ["lint", "quest", "ts"]),
            ("ts/fixtures/bindgen/tests/new.rs", ["lint", "quest", "ts"]),
            ("driver/lean/tests/fixture/build.rs", ["lint", "quest", "driver", "lean"]),
        ):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), expected)
                self.reset()

    def test_an_implicit_member_selects_the_nightly_workspace(self):
        # Cargo makes a path dependency within the workspace a member, though the root
        # manifest never lists it.
        for path, own in (
            ("go/fixtures/items/dep/Cargo.toml", ["go"]),
            ("ts/fixtures/crates/dep/Cargo.toml", []),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), sorted(["lint", "quest", "driver", "ffi", "ts"] + own, key=EVERYTHING.index))
                self.reset()

    def test_an_addition_beside_globbed_members_selects_the_nightly_workspace(self):
        # Cargo lists a directory the root manifest's members glob, as it finds new members.
        self.commit("Cargo.toml")
        (self.repo / "Cargo.toml").write_text('[workspace]\nmembers = [\n    "ts/fixtures/lang/*",\n]\n')
        self.git("commit", "-qam", "members")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.add("ts/fixtures/lang/coverage-probe")
        self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "ts"])
        self.reset()
        self.add("ts/fixtures/lang/args/notes.txt")
        self.assertEqual(self.select(), ["lint", "quest", "ts"])

    def test_a_member_s_sources_select_only_its_module(self):
        # Their content is the member's own: only adding or removing one reaches the others.
        for path, own in (
            ("ts/fixtures/lang/args/src/lib.rs", ["ts"]),
            ("ffi/tests/fixtures.rs", ["ffi"]),
            ("driver/pub/src/main.rs", ["driver"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest"] + own)
                self.reset()

    def test_paths_take_a_status(self):
        for line, expected in (
            ("ts/fixtures/lang/args/src/lib.rs", ["lint", "quest", "ts"]),
            ("M\tts/fixtures/lang/args/src/lib.rs", ["lint", "quest", "ts"]),
            ("A\tts/fixtures/lang/args/src/lib.rs", ["lint", "quest", "driver", "ffi", "ts"]),
            ("D\tts/fixtures/lang/args/src/lib.rs", ["lint", "quest", "driver", "ffi", "ts"]),
        ):
            with self.subTest(line=line):
                result = subprocess.run(
                    ["bash", "sh/dispatch.sh", "ci", "--paths", "--query"],
                    cwd=self.repo, env=self.env, input=line + "\n", text=True, capture_output=True,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.split(), expected)

    def test_a_lean_diff_with_a_shared_input_still_selects_lean(self):
        self.change("driver/lean/src/lib.rs", "flake.nix")
        self.assertEqual(self.select(), SHARED + ["lean"])

    def test_the_nightly_workspace_selects_each_project_on_it(self):
        for path in ("rust-toolchain.toml", "Cargo.lock", ".config/nextest.toml"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "ts"])
                self.reset()
        # dispatch's tests read the root manifest too.
        self.change("Cargo.toml")
        self.assertEqual(self.select(), ["lint", "quest", "sh", "driver", "ffi", "ts"])

    def test_project_stable_toolchains_select_their_projects(self):
        for project, expected in (
            ("kla", ["kla"]),
            ("release", ["release"]),
            ("ffi/runtime/std", ["package", "ffi"]),
        ):
            with self.subTest(project=project):
                self.change(f"{project}/rust-toolchain.toml")
                self.assertEqual(self.select(), ["lint", "quest", *expected])
                self.reset()

    def test_a_go_diff_with_a_shared_input_still_selects_go(self):
        self.change("go/src/lib.rs", "flake.nix")
        self.assertEqual(self.select(), [m for m in EVERYTHING if m != "lean"])

    def test_lint_only_paths_select_only_the_lints(self):
        for path in (
            "bench/ffi/run.sh",
            "bench/generation/README.md",
            "bench/generation/run.py",
            "sh/check-toolchains.py",
            "README.md",
            ".claude/settings.json",
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest"])
                self.reset()

    def test_other_prose_in_a_project_still_selects_it(self):
        for path, expected in (
            # A fixture's expected output is Markdown its test compares with.
            ("ts/fixtures/census/census.md", ["lint", "quest", "ts"]),
            # Cargo looks for a crate's README.
            ("ffi/README.md", ["lint", "quest", "ffi"]),
            ("driver/pub/README.md", ["lint", "quest", "driver"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), expected)
                self.reset()

    def test_project_justfiles_and_the_ts_moq_pin_select_their_projects(self):
        for project in ("ffi", "ts", "driver", "kla", "release", "go"):
            with self.subTest(project=project):
                self.change(f"{project}/justfile")
                self.assertEqual(self.select(), ["lint", "quest", project])
                self.reset()
        # The moq pin is in a workspace of its own.
        model = "ts/fixtures/model/Cargo.toml"
        self.add(model)
        (self.repo / model).write_text("[workspace]\n")
        self.git("add", model)
        self.git("commit", "-qm", "model workspace")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.change(model)
        self.assertEqual(self.select(), ["lint", "quest", "ts"])

    def test_root_just_opens_only_the_requested_project(self):
        shutil.copy(DISPATCH.parent.parent / "justfile", self.repo / "justfile")
        self.add("kla/justfile", "ts/justfile")
        (self.repo / "ts/justfile").write_text("this justfile cannot be parsed\n")
        (self.repo / "kla/justfile").write_text(
            '[positional-arguments]\n'
            'probe first second third:\n'
            '    @printf "%s\\n" "$PWD" {{ quote(invocation_directory()) }} "$@"\n'
            'next:\n'
            '    @echo next\n'
        )
        caller = self.repo / "sh"
        result = subprocess.run(
            ["just", "kla", "probe", "with space", "", "--flag", "next"],
            cwd=caller, env=self.env, text=True, capture_output=True, check=True,
        )
        self.assertEqual(result.stdout.splitlines(), [str(self.repo / "kla"), str(caller), "with space", "", "--flag", "next"])

    def test_paths_on_stdin_select_without_git(self):
        for paths, expected in (
            ("ffi/release/coverage-probe\n", ["lint", "quest", "package", "ffi"]),
            ("ffi/FACADE.md\n", ["lint", "quest", "ffi"]),
            ("flake.nix\nffi/FACADE.md\n", SHARED),
            ("", ["lint", "quest"]),
        ):
            with self.subTest(paths=paths):
                result = subprocess.run(
                    ["bash", "sh/dispatch.sh", "ci", "--paths", "--query"],
                    cwd=self.repo, env=self.env, input=paths, text=True, capture_output=True,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.split(), expected)

    def test_empty_diff_keeps_the_lints(self):
        self.assertEqual(self.select(), ["lint", "quest"])
        self.assertEqual(self.select(""), ["lint", "quest"])

    def test_shared_inputs_select_everything(self):
        for path in (
            "flake.nix",
            "flake.lock",
            "rust-toolchain-stable.toml",
            "justfile",
            ".github/workflows/nightly.yml",
            "sh/dispatch.sh",
            ".gitignore",
            ".gitattributes",
            # An unmapped project runs everything until the map claims it.
            "next/src/lib.rs",
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), SHARED)
                self.git("checkout", "-q", ".")
                self.reset()

    def test_all_selects_everything(self):
        self.assertEqual(self.select("--all"), EVERYTHING)

    def test_only_selects_the_named_modules_in_the_map_order(self):
        # The diff is ignored: the named modules run, whatever changed.
        self.change("flake.nix")
        self.assertEqual(self.select("--only=ts,lint,ts"), ["lint", "ts"])
        self.assertEqual(self.select("--only=go"), ["go"])

    def test_only_refuses_an_unknown_or_empty_module(self):
        for arg in ("--only=", "--only=lint,", "--only=lint,docs", "--only=lint ts"):
            with self.subTest(arg=arg):
                result = self.query(arg)
                self.assertEqual(result.returncode, 2, result.stderr)

    def test_deletions_count(self):
        self.commit("ts/src/lower/mod.rs", "ts/src/lib.rs")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        (self.repo / "ts/src/lower/mod.rs").unlink()
        self.assertEqual(self.select(), ["lint", "quest", "ts"])
        # A crate root's deletion is a target cargo stops finding, in every module's load.
        (self.repo / "ts/src/lib.rs").unlink()
        self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "ts"])

    def test_base_changes_since_the_branch_do_not_count(self):
        branch = self.git("rev-parse", "HEAD")
        self.commit("go/src/lower.rs")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "-b", "work", branch)
        self.commit("ts/src/lower.rs")
        self.assertEqual(self.select(), ["lint", "quest", "ts"])

    def test_land_gate_base_comes_before_origin_main(self):
        base = self.git("rev-parse", "HEAD")
        self.commit("ts/src/lower/mod.rs")
        # The gate's clone has no remote; origin/main standing at HEAD selects nothing.
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.assertEqual(self.select(), ["lint", "quest"])
        self.env["QUEST_LAND_BASE"] = base
        self.assertEqual(self.select(), ["lint", "quest", "ts"])
        # An explicit base still wins.
        self.assertEqual(self.select("HEAD"), ["lint", "quest"])

    def test_an_unknown_base_fails(self):
        result = self.query("no-such-ref")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("no-such-ref", result.stderr)

    def test_usage_errors(self):
        for args in (["deploy"], ["ci", "origin/main", "--all"], ["ci", "a", "--query", "extra"]):
            with self.subTest(args=args):
                result = subprocess.run(
                    ["bash", "sh/dispatch.sh", *args], cwd=self.repo, env=self.env, text=True, capture_output=True
                )
                self.assertEqual(result.returncode, 2, result.stderr)


class LaneTests(unittest.TestCase):
    """A module's lanes run at once, and the first failure ends the others."""

    setUp = SelectTests.setUp
    git = SelectTests.git

    def write(self, path, body):
        file = self.repo / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(body)
        return file

    def run_ffi(self, surface, tests, exports):
        # ffi's lanes: the surface script and `just ffi moq-c ...` for its exports, and
        # `just ffi test` for its tests, through a `just` that runs scripts instead.
        self.write("ffi/surface/test_surface.py", surface)
        self.write("tests.sh", tests)
        self.write("exports.sh", exports)
        just = self.write(
            "bin/just",
            '#!/usr/bin/env bash\nif [ "$*" = "ffi test" ]; then exec bash tests.sh; fi\nexec bash exports.sh\n',
        )
        just.chmod(0o755)
        env = {**self.env, "PATH": f"{just.parent}:{self.env['PATH']}"}
        return subprocess.run(
            ["bash", "sh/dispatch.sh", "test", "--only=ffi"],
            cwd=self.repo,
            env=env,
            text=True,
            capture_output=True,
            timeout=60,
        )

    def test_each_lane_runs_and_names_its_lines(self):
        result = self.run_ffi("print('surface ok')\n", "echo tests ok\n", "echo exports ok\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        # Any host but x86_64 Linux also prints a note that the queue checks the surface files.
        lines = [line for line in result.stdout.splitlines() if "the queue checks" not in line]
        self.assertEqual(
            sorted(lines),
            ["[ffi] tests ok", "[ffi_exports] exports ok", "[ffi_exports] surface ok"],
        )

    def test_a_lane_fails_at_any_of_its_commands(self):
        result = self.run_ffi("raise SystemExit(3)\n", "echo tests ok\n", "echo exports ok\n")
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertIn("test ffi_exports failed", result.stderr)
        self.assertNotIn("exports ok", result.stdout)

    def test_a_failed_lane_waits_for_the_others(self):
        # The tests lane ends only once the exports lane has failed and exited.
        result = self.run_ffi(
            "",
            "while [ ! -s failed ]; do sleep 0.1; done\n"
            "while kill -0 $(cat failed) 2>/dev/null; do sleep 0.1; done\n"
            "echo tests ok\ntouch finished\n",
            "echo $$ > failed\nexit 3\n",
        )
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertIn("test ffi_exports failed with 3", result.stderr)
        self.assertIn("[ffi] tests ok", result.stdout)
        self.assertTrue((self.repo / "finished").exists(), "the dispatcher returned before the tests lane ended")


if __name__ == "__main__":
    unittest.main()
