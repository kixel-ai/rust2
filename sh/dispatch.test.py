#!/usr/bin/env python3
"""Check sh/dispatch.sh's selection against real diffs in a scratch repository."""

import contextlib
import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

DISPATCH = Path(__file__).with_name("dispatch.sh").resolve()
# The vango tests the map says need a user namespace.
USERNS = len(re.findall(r"^needs test_vango:\S+ userns$", DISPATCH.read_text(), re.M))
EVERYTHING = ["lint", "quest", "sh", "package", "release", "vango", "ir", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "cancel", "step", "web", "xtask", "driver", "ffi", "interop", "ts"]
# The modules a load of each workspace reaches.
STABLE = ["package", "release", "vango", "ir", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "cancel", "step", "web"]
NIGHTLY = ["driver", "ffi", "interop", "ts"]
NIGHTLY_LOADS = ["vango", *NIGHTLY]
XTASK = ["release", "vango", "xtask", *NIGHTLY]
# A test of ffi's that the tests declare bound to x86_64 Linux, as refused on aarch64 Linux.
BOUND = "needs test_ffi:api_bound 'host=Linux x86_64'\n"
AARCH64 = ["==> refused test ffi:api_bound: runs only on Linux x86_64, not Linux aarch64"]
# The stdin of each bash the tests start: bash takes a socket for its stdin, as an agent's
# harness may leave it, as rsh's, and runs ~/.bashrc, whose PATH would hide the tests' stubs.
NO_INPUT = subprocess.DEVNULL


class SelectTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name).resolve()
        (self.repo / "nightly").mkdir(parents=True)
        (self.repo / "sh").mkdir()
        shutil.copy(DISPATCH, self.repo / "sh" / "dispatch.sh")
        # Each workspace's manifest, and the fixtures' workspaces, whose `[workspace]` keeps them
        # out of the nightly workspace.
        for manifest in ("Cargo.toml", "nightly/Cargo.toml"):
            shutil.copy(DISPATCH.parent.parent / manifest, self.repo / manifest)
        for fixtures in ("ffi/fixtures", "nightly/ts/fixtures"):
            (self.repo / fixtures).mkdir(parents=True)
            (self.repo / fixtures / "Cargo.toml").write_text("[workspace]\n")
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

    @contextlib.contextmanager
    def subTest(self, msg=None, **params):
        """A case whose changes are undone even when it fails, so the next starts from the base."""
        try:
            with super().subTest(msg, **params):
                yield
        finally:
            self.reset()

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
            stdin=NO_INPUT,
            text=True,
            capture_output=True,
        )

    def select(self, *base):
        result = self.query(*base)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.split()

    def test_projects_select_themselves_and_the_lints(self):
        for paths, expected in (
            (["nightly/ts/src/lib.rs"], ["lint", "quest", "interop", "ts"]),
            (["nightly/ts/src/lower/mod.rs", "bench/generation/README.md"], ["lint", "quest", "interop", "ts"]),
            (["ffi/cli/src/lib.rs"], ["lint", "quest", "ffi", "interop"]),
            # rust2-c embeds rust2-std's ABI and manifest, and std.json's versions.
            (["ffi/std/lib.rs"], ["lint", "quest", "package", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/std/borrow.rs"], ["lint", "quest", "package", "ffi", "interop"]),
            (["ffi/release/std.json"], ["lint", "quest", "package", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/pack/src/web.rs"], ["lint", "quest", "package", "ffi"]),
            (["ffi/pack/src/surface.rs"], ["lint", "quest", "package", "ffi"]),
            # The stable generators build rust2-c and rust2-ir, and the drivers build them by path.
            (["ffi/ir/src/lib.rs"], ["lint", "quest", "ir", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "driver", "ffi", "interop"]),
            (["ffi/c/src/abi.rs"], ["lint", "quest", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            # std.h and std.hpp are rust2-c's, and the C std package's.
            (["ffi/c/runtime/std.h"], ["lint", "quest", "package", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/js/runtime/std.ts"], ["lint", "quest", "package", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/js/runtime/std.json"], ["lint", "quest", "package", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/wasm/runtime/rt.ts"], ["lint", "quest", "wasm", "ffi", "interop"]),
            (["ffi/node/src/convert.rs"], ["lint", "quest", "node", "ffi", "interop"]),
            (["ffi/node/runtime/rt.rs"], ["lint", "quest", "node", "ffi", "interop"]),
            (["ffi/std/relay.rs"], ["lint", "quest", "package", "node", "ffi", "interop"]),
            (["LICENSE-MIT"], ["lint", "quest", "package", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/kt/src/lib.rs"], ["lint", "quest", "kt", "ffi", "interop"]),
            (["ffi/kt/runtime/jni.rs"], ["lint", "quest", "kt", "ffi", "interop"]),
            (["ffi/kt/runtime/std.kt"], ["lint", "quest", "package", "kt", "ffi", "interop"]),
            (["ffi/kt/runtime/types.kt"], ["lint", "quest", "package", "kt", "ffi", "interop"]),
            (["ffi/kt/runtime/refs.kt"], ["lint", "quest", "package", "kt", "ffi", "interop"]),
            (["ffi/kt/runtime/handle.kt"], ["lint", "quest", "package", "kt", "ffi", "interop"]),
            (["ffi/py/src/lib.rs"], ["lint", "quest", "py", "ffi", "interop"]),
            (["ffi/py/runtime/python.rs"], ["lint", "quest", "py", "ffi", "interop"]),
            (["ffi/py/runtime/std.py"], ["lint", "quest", "package", "py", "ffi", "interop"]),
            (["step/src/lib.rs"], ["lint", "quest", "release", "vango", "step", "xtask", *NIGHTLY]),
            # The host fixture's export builds rust2-web-host and rust2-web-streams for the web module.
            (["web/host/src/lib.rs"], ["lint", "quest", "web", "ffi"]),
            # The codecs fixture's export builds rust2-web-codecs for the web module.
            (["web/codecs/src/video.rs"], ["lint", "quest", "web", "ffi"]),
            (["web/streams/src/reader.rs"], ["lint", "quest", "web", "ffi"]),
            # The message fixture's export builds rust2-web-message and its derive.
            (["web/message/derive/src/lib.rs"], ["lint", "quest", "web", "ffi"]),
            # The transport fixture's export builds rust2-web-transport.
            (["web/transport/src/web_socket.rs"], ["lint", "quest", "web", "ffi"]),
            (["web/rustfmt.toml"], EVERYTHING),
            (["vango/crates/vango-cache/src/lib.rs"], ["lint", "quest", "vango"]),
            (["nightly/driver/cancel/src/main.rs"], ["lint", "quest", "driver"]),
            (["cancel/src/lib.rs"], ["lint", "quest", "cancel", "driver"]),
            (["cancel/Cargo.toml"], ["lint", "quest", *STABLE, "driver", "ffi", "interop"]),
            (["release/src/main.rs"], ["lint", "quest", "release"]),
            # xtask runs release, vango, and all nightly recipes, and cargo reads all of it.
            (["bench/ffi/compile.sh"], ["lint", "quest", "xtask"]),
            (["xtask/src/project.rs"], ["lint", "quest", *XTASK]),
            (["vango/crates/vango-graph/src/lint.rs"], ["lint", "quest", *XTASK]),
            (["xtask/src/cut.rs"], ["lint", "quest", *XTASK]),
            (["ffi/pack/src/freeze.rs"], ["lint", "quest", "package", "ffi"]),
            (["moq.toml"], ["lint", "quest", "ffi", "interop", "ts"]),
            (["ffi/HEAD"], ["lint", "quest", "package", "ffi"]),
            (["vango/crates/vango/src/harness/adapter.rs"], ["lint", "quest", "vango", "driver"]),
            (["nightly/ts/fixtures/codec/src/lib.rs"], ["lint", "quest", "driver", "interop", "ts"]),
            (["nightly/driver/vm/src/lib.rs"], ["lint", "quest", "driver"]),
            (["nightly/driver/vango/src/lib.rs"], ["lint", "quest", "driver"]),
            (["quest/m0/example.md"], ["lint", "quest"]),
            (["sh/dispatch.test.py"], ["lint", "quest", "sh"]),
            (["sh/coverage.test.py"], ["lint", "quest", "sh"]),
            (["nix/tools.nix"], EVERYTHING),
            (["sh/promotion.py"], ["lint", "quest", "sh"]),
            (["sh/promotion.test.py"], ["lint", "quest", "sh"]),
            # The exporter no longer owns all of ffi/.
            (["ffi/release/package.py"], ["lint", "quest", "package", "ffi"]),
            (["ffi/release/README.md"], ["lint", "quest", "package", "ffi"]),
            (["ffi/FACADE.md"], ["lint", "quest", "ffi"]),
            # Cargo, clippy, rustfmt, and git look for their configs above rust2-std too.
            (["ffi/.cargo/config.toml"], ["lint", "quest", "package", "ffi", "interop"]),
            # Clippy and rustfmt look for their configs above rust2-ir and rust2-c too.
            (["ffi/.clippy.toml"], ["lint", "quest", "package", "ir", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/rustfmt.toml"], ["lint", "quest", "package", "ir", "c", "cpp", "swift", "go", "kt", "py", "js", "wasm", "node", "ffi", "interop"]),
            (["ffi/.gitignore"], ["lint", "quest", "package", "ffi", "interop"]),
            (["ffi/runtime/rustfmt.toml"], ["lint", "quest", "ffi"]),
            (["ffi/cpp/runtime/payload.hpp"], ["lint", "quest", "package", "cpp", "ffi", "interop"]),
            (["ffi/go/runtime/rt.go"], ["lint", "quest", "package", "go", "ffi", "interop"]),
            (["ffi/swift/runtime/std.swift"], ["lint", "quest", "package", "swift", "ffi", "interop"]),
            (["ffi/swift/runtime/module.modulemap"], ["lint", "quest", "package", "swift", "ffi", "interop"]),
            (["ffi/cpp/src/lib.rs"], ["lint", "quest", "cpp", "ffi", "interop"]),
            (["ffi/swift/src/lib.rs"], ["lint", "quest", "swift", "ffi", "interop"]),
            (["ffi/go/src/lib.rs"], ["lint", "quest", "go", "ffi", "interop"]),
            (["nightly/ts/src/lib.rs", "ffi/cli/src/lib.rs"], ["lint", "quest", "ffi", "interop", "ts"]),
        ):
            with self.subTest(paths=paths):
                self.change(*paths)
                self.assertEqual(self.select(), expected)

    def test_the_driver_selects_its_dependents(self):
        self.change("nightly/driver/src/lib.rs")
        self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "interop", "ts"])

    def test_standalone_driver_sources_skip_the_drivers_dependents(self):
        self.change("nightly/driver/lite/src/rules.rs", "nightly/driver/vm/src/lib.rs")
        self.assertEqual(self.select(), ["lint", "quest", "driver"])
        self.change("nightly/driver/src/lib.rs")
        self.assertEqual(self.select(), ["lint", "quest", "driver", "ffi", "interop", "ts"])

    def test_cargo_discovery_paths_select_the_nightly_workspace(self):
        # Cargo loads every member's manifest and looks for its targets and README.
        for path in ("nightly/ts/Cargo.toml", "nightly/extract/Cargo.toml", "nightly/driver/lite/Cargo.toml"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *NIGHTLY_LOADS])
        for path in (
            "nightly/ts/src/bin/tool.rs",
            "nightly/ts/benches/new.rs",
            "nightly/ts/examples/new.rs",
            "nightly/extract/src/lib.rs",
            "nightly/extract/README.md",
        ):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), ["lint", "quest", *NIGHTLY_LOADS])

    def test_cargo_discovery_paths_select_the_stable_workspace(self):
        for path in ("release/Cargo.toml", "vango/crates/vangod/Cargo.toml", "ffi/cli/Cargo.toml", "ffi/tests/Cargo.toml"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, "ffi", "interop"])
        for path in ("ffi/std/Cargo.toml", "ffi/pack/Cargo.toml", "ffi/c/Cargo.toml", "ffi/wasm/Cargo.toml"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, "ffi", "interop"])
        for path in ("vango/crates/vangod/tests/new.rs", "release/src/bin/tool.rs", "ffi/tests/README.md"):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, "ffi", "interop"])
        # Cargo fingerprints ffi package files even outside nightly path dependencies.
        for path in ("ffi/std/README.md", "ffi/pack/tests/new.rs", "ffi/c/README.md", "ffi/kt/README.md", "ffi/py/README.md",
                     "ffi/js/README.md", "ffi/wasm/README.md", "ffi/node/README.md"):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, "ffi", "interop"])

    def test_the_shared_crates_discovery_paths_select_both_workspaces(self):
        # The nightly workspace also loads the stable crates its members depend on by path.
        for directory in ("ffi/ir", "nightly/driver/launch", "step"):
            path = f"{directory}/Cargo.toml"
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, *(["xtask"] if path.startswith("step/") else []), *NIGHTLY])
        for path in ("ffi/ir/src/main.rs", "step/tests/new.rs", "ffi/ir/README.md"):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, *(["xtask"] if path.startswith("step/") else []), *NIGHTLY])

    def test_the_fixture_workspaces_select_only_their_modules(self):
        # Each is a workspace of its own, which cargo never reads for the nightly workspace's. ts's
        # builds interop's flate fixture too, while ffi fixtures are independent.
        for path, modules in (
            ("ffi/fixtures/Cargo.toml", ["ffi"]),
            ("ffi/fixtures/Cargo.lock", ["ffi"]),
            ("ffi/fixtures/api/Cargo.toml", ["ffi"]),
            ("nightly/ts/fixtures/Cargo.toml", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/Cargo.lock", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/lang/ints/Cargo.toml", ["driver", "interop", "ts"]),
            # A path dependency within one is its member, not the root's.
            ("nightly/ts/fixtures/crates/dep/Cargo.toml", ["driver", "interop", "ts"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *modules])
        for path, modules in (
            ("ffi/fixtures/next/Cargo.toml", ["ffi"]),
            ("ffi/fixtures/api/examples/new.rs", ["ffi"]),
            ("nightly/ts/fixtures/lang/harness.rs", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/targeteqyBI7/CACHEDIR.TAG", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/rustc", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/lang/next/Cargo.toml", ["driver", "interop", "ts"]),
            ("nightly/ts/fixtures/lang/slices/src/args.rs", ["interop", "ts"]),
            ("nightly/ts/fixtures/codec/examples/new.rs", ["driver", "interop", "ts"]),
        ):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), ["lint", "quest", *modules])

    def test_a_standalone_workspace_beside_the_members_selects_only_its_module(self):
        # A crate in a workspace of its own, such as a fixture with its own lockfile, is no
        # member: cargo never reads it for the others.
        for root in ("nightly/ts/fixtures/bindgen", "ffi/tests/fixture"):
            (self.repo / root).mkdir(parents=True)
            (self.repo / root / "Cargo.toml").write_text("[package]\n\n[workspace]\n")
        self.commit("ffi/tests/fixture/dep/Cargo.toml")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        for path, expected in (
            ("nightly/ts/fixtures/bindgen/Cargo.toml", ["lint", "quest", "interop", "ts"]),
            ("ffi/tests/fixture/Cargo.toml", ["lint", "quest", "ffi"]),
            # A path dependency within it is its member, not the root's.
            ("ffi/tests/fixture/dep/Cargo.toml", ["lint", "quest", "ffi"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), expected)
        for path, expected in (
            ("nightly/ts/fixtures/bindgen/src/main.rs", ["lint", "quest", "interop", "ts"]),
            ("nightly/ts/fixtures/bindgen/tests/new.rs", ["lint", "quest", "interop", "ts"]),
            ("ffi/tests/fixture/build.rs", ["lint", "quest", "ffi"]),
            # ffi/tests is now a package, so this is no auto-discovered integration test.
            ("ffi/tests/fixture/main.rs", ["lint", "quest", "ffi"]),
        ):
            with self.subTest(path=path):
                self.add(path)
                self.assertEqual(self.select(), expected)

    def test_an_implicit_member_selects_the_nightly_workspace(self):
        # Cargo makes a path dependency within the workspace a member, though the root
        # manifest never lists it.
        self.change("nightly/ts/dep/Cargo.toml")
        self.assertEqual(self.select(), ["lint", "quest", *NIGHTLY_LOADS])

    def test_a_member_s_sources_select_only_its_module(self):
        # Their content is the member's own: only adding or removing one reaches the others.
        for path, own in (
            ("nightly/ts/fixtures/lang/slices/src/args.rs", ["interop", "ts"]),
            ("ffi/tests/fixtures.rs", ["ffi"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest"] + own)

    def test_paths_take_a_status(self):
        for line, expected in (
            ("nightly/extract/src/lib.rs", ["lint", "quest", "driver", "ffi", "interop"]),
            ("M\tnightly/extract/src/lib.rs", ["lint", "quest", "driver", "ffi", "interop"]),
            ("A\tnightly/extract/src/lib.rs", ["lint", "quest", *NIGHTLY_LOADS]),
            ("D\tnightly/extract/src/lib.rs", ["lint", "quest", *NIGHTLY_LOADS]),
        ):
            with self.subTest(line=line):
                result = subprocess.run(
                    ["bash", "sh/dispatch.sh", "ci", "--paths", "--query"],
                    cwd=self.repo, env=self.env, input=line + "\n", text=True, capture_output=True,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.split(), expected)

    def test_each_workspace_s_files_select_each_project_on_it(self):
        for path in ("nightly/rust-toolchain.toml", "nightly/Cargo.toml", "nightly/Cargo.lock",
                     "nightly/.config/nextest.toml"):
            with self.subTest(path=path):
                self.change(path)
                # dispatch's own tests copy the manifest.
                sh = ["sh"] if path == "nightly/Cargo.toml" else []
                modules = NIGHTLY_LOADS if path in ("nightly/Cargo.toml", "nightly/Cargo.lock") else NIGHTLY
                self.assertEqual(self.select(), ["lint", "quest", *sh, *modules])
        for path in ("Cargo.lock", ".config/nextest.toml"):
            with self.subTest(path=path):
                self.change(path)
                ts = ["ts"] if path == "Cargo.lock" else []
                self.assertEqual(self.select(), ["lint", "quest", *STABLE, "ffi", "interop", *ts])
        for path in ("xtask/Cargo.toml", "xtask/Cargo.lock"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", *XTASK])
        # The nightly workspace reads the stable one's manifest to place the crates it shares.
        self.change("Cargo.toml")
        self.assertEqual(self.select(), ["lint", "quest", "sh", *STABLE, "xtask", *NIGHTLY])

    def test_lint_only_paths_select_only_the_lints(self):
        for path in (
            "bench/ffi/simd128.sh",
            "bench/generation/README.md",
            "bench/generation/consumers/base.ts",
            "nix/windows-overrides.toml",
            "mise.windows.toml",
            "mise.windows.lock",
            ".miserc.toml",
            ".mise/locks/mise.windows/npm-typescript/7.0.2/package.json",
            "README.md",
            "site/public/index.html",
            ".claude/settings.json",
            # actionlint checks every workflow, which no module but package reads.
            ".github/workflows/nightly.yml",
            ".github/workflows/next.yml",
            ".github/actions/nix/action.yml",
            ".github/dependabot.yml",
            ".github/actionlint.yaml",
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest"])

    def test_a_lint_only_path_a_module_claims_selects_it(self):
        # package's tests check std.yml and bindings.yml.
        for path in (".github/workflows/std.yml", ".github/workflows/bindings.yml"):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), ["lint", "quest", "package"])

    def test_other_prose_in_a_project_still_selects_it(self):
        for path, expected in (
            # A fixture's expected output is Markdown its test compares with.
            ("nightly/ts/fixtures/census/census.md", ["lint", "quest", "interop", "ts"]),
            # Cargo looks for a crate's README.
            ("ffi/README.md", ["lint", "quest", "ffi"]),
            ("nightly/ts/README.md", ["lint", "quest", "interop", "ts"]),
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), expected)

    def test_ts_moq_pin_selects_ts(self):
        # The moq pin is in a workspace of its own.
        model = "nightly/ts/fixtures/model/Cargo.toml"
        self.add(model)
        (self.repo / model).write_text("[workspace]\n")
        self.git("add", model)
        self.git("commit", "-qm", "model workspace")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.change(model)
        self.assertEqual(self.select(), ["lint", "quest", "interop", "ts"])

    def test_root_just_runs_xtask_apart_from_cargo(self):
        # A cargo that records how the root justfile builds xtask, and an xtask that reports how
        # it runs, as the project recipes reach it.
        shutil.copy(DISPATCH.parent.parent / "justfile", self.repo / "justfile")
        stubs = self.repo / "stubs"
        stubs.mkdir()
        (stubs / "cargo").write_text(
            '#!/usr/bin/env bash\n'
            'printf "%s\\n" "$@" > cargo.args\n'
            'env > cargo.env\n'
        )
        xtask = self.repo / "target/xtask/debug/xtask"
        xtask.parent.mkdir(parents=True)
        xtask.write_text(
            '#!/usr/bin/env bash\n'
            'printf "%s\\n" "$PWD" "$RUST2_INVOCATION_DIR" "${CARGO-unset}" "${RUSTUP_TOOLCHAIN-unset}" "$@"\n'
        )
        for stub in (stubs / "cargo", xtask):
            stub.chmod(0o755)
        self.env["PATH"] = f"{stubs}{os.pathsep}{self.env['PATH']}"
        caller = self.repo / "sh"
        root = subprocess.run(["bash", "-c", "pwd"], cwd=self.repo, env=self.env, text=True, capture_output=True, check=True).stdout.strip()
        for args in (["cut", "--dry-run", "abc123"], ["driver", "lite", "--", "with space", ""], ["ts", "test", "-E", "test(a b)"],
                     ["ffi", "standin", "", "web"], ["ffi", "moq-c", "--check-surface"], ["ffi", "moq-write"],
                     ["ffi", "moq-api", "armv7-linux-androideabi", "with space"], ["ffi", "transcripts", "a b"],
                     ["ffi", "count", "compare", "base"], ["ffi", "mbx-shim", "mir-sysroot"]):
            result = subprocess.run(
                ["just", *args],
                cwd=caller, env={**self.env, "CARGO": "/outer/cargo", "RUSTUP_TOOLCHAIN": "stable", "RUSTC_WORKSPACE_WRAPPER": "/clippy-driver"},
                stdin=NO_INPUT, text=True, capture_output=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.splitlines(), [root, str(caller), "unset", "unset", *args])
        # Built into a target directory of its own, without the caller's cargo context.
        self.assertEqual((self.repo / "cargo.args").read_text().split(), ["build", "--quiet", "--locked", "--manifest-path", "xtask/Cargo.toml", "--target-dir", "target/xtask"])
        built = dict(line.split("=", 1) for line in (self.repo / "cargo.env").read_text().splitlines() if "=" in line)
        for name in ("CARGO", "RUSTUP_TOOLCHAIN", "RUSTC_WORKSPACE_WRAPPER"):
            self.assertNotIn(name, built)

    def test_paths_on_stdin_select_without_git(self):
        for paths, expected in (
            ("ffi/release/coverage-probe\n", ["lint", "quest", "package", "ffi"]),
            ("A\tffi/new.md\n", ["lint", "quest", "ffi", "interop"]),
            ("ffi/FACADE.md\n", ["lint", "quest", "ffi"]),
            ("flake.nix\nffi/FACADE.md\n", EVERYTHING),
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
            # The dev shell's stable rustc, which the drivers' tests build glue with too.
            "rust-toolchain.toml",
            "justfile",
            "sh/dispatch.sh",
            ".gitignore",
            ".gitattributes",
            # An unmapped project runs everything until the map claims it.
            "next/src/lib.rs",
        ):
            with self.subTest(path=path):
                self.change(path)
                self.assertEqual(self.select(), EVERYTHING)

    def test_all_selects_everything(self):
        self.assertEqual(self.select("--all"), EVERYTHING)

    def test_only_selects_the_named_modules_in_the_map_order(self):
        # The diff is ignored: the named modules run, whatever changed.
        self.change("flake.nix")
        self.assertEqual(self.select("--only=ts,lint,ts"), ["lint", "ts"])

    def test_only_refuses_an_unknown_or_empty_module(self):
        for arg in ("--only=", "--only=lint,", "--only=lint,docs", "--only=lint ts"):
            with self.subTest(arg=arg):
                result = self.query(arg)
                self.assertEqual(result.returncode, 2, result.stderr)

    def test_deletions_count(self):
        self.commit("nightly/ts/src/lower/mod.rs", "nightly/ts/src/lib.rs")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        (self.repo / "nightly/ts/src/lower/mod.rs").unlink()
        self.assertEqual(self.select(), ["lint", "quest", "interop", "ts"])
        # A crate root's deletion is a target cargo stops finding, in every module's load.
        (self.repo / "nightly/ts/src/lib.rs").unlink()
        self.assertEqual(self.select(), ["lint", "quest", *NIGHTLY_LOADS])

    def test_base_changes_since_the_branch_do_not_count(self):
        branch = self.git("rev-parse", "HEAD")
        self.commit("ffi/cli/src/lib.rs")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "-b", "work", branch)
        self.commit("nightly/ts/src/lower.rs")
        self.assertEqual(self.select(), ["lint", "quest", "interop", "ts"])

    def test_land_gate_base_comes_before_origin_main(self):
        base = self.git("rev-parse", "HEAD")
        self.commit("nightly/ts/src/lower/mod.rs")
        # The gate's clone has no remote; origin/main standing at HEAD selects nothing.
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.assertEqual(self.select(), ["lint", "quest"])
        self.env["QUEST_LAND_BASE"] = base
        self.assertEqual(self.select(), ["lint", "quest", "interop", "ts"])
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
                    ["bash", "sh/dispatch.sh", *args], cwd=self.repo, env=self.env, stdin=NO_INPUT, text=True, capture_output=True
                )
                self.assertEqual(result.returncode, 2, result.stderr)


class LaneTests(unittest.TestCase):
    """A module's lanes run at once, a failure waits for the others, and what the host can't
    run is refused and named last."""

    git = SelectTests.git

    def setUp(self):
        SelectTests.setUp(self)
        self.bin = self.repo / "bin"
        self.host("Linux x86_64")
        self.env["PATH"] = f"{self.bin}{os.pathsep}{self.env['PATH']}"
        # The commands, variables, and namespaces the tests need, met whatever the host lacks,
        # so only what a test declares is refused.
        for line in DISPATCH.read_text().splitlines():
            if not line.startswith("needs test_") or ":" not in line.split()[1]:
                continue
            need = line.split()[2]
            if need.startswith("env="):
                self.env[need.removeprefix("env=")] = "set"
            elif need == "userns":
                self.write("sh/userns.py", "")
                if os.name == "nt":
                    self.write("bin/python3", '#!/usr/bin/env bash\nexec python "$@"\n')
            elif not need.startswith("'host="):
                self.write(f"bin/{need}", "#!/usr/bin/env bash\n")

    def write(self, path, body):
        file = self.repo / path
        file.parent.mkdir(parents=True, exist_ok=True)
        # LF, which any bash runs, where Windows' default would write CRLF.
        file.write_text(body, newline="\n")
        file.chmod(0o755)
        return file

    def bound(self):
        """Declare BOUND beside the ffi tests' lane."""
        script = self.repo / "sh/dispatch.sh"
        text = script.read_text()
        self.assertIn("test_ffi() {", text)
        script.write_text(text.replace("test_ffi() {", BOUND + "test_ffi() {", 1), newline="\n")

    def host(self, host):
        """Report `host` as `uname -sm`, and its first word as `uname -s`."""
        self.write("bin/uname", f'#!/usr/bin/env bash\nif [ "$1" = -s ]; then echo {host.split()[0]}; else echo {host}; fi\n')

    def dispatch(self, *args, timeout=60):
        """Run sh/dispatch.sh, ending it and its lanes if it outlives `timeout`: a lane left
        running holds the pipes open, so the output would never end."""
        # Its own pid, as bash's `kill` names it: on Windows, Python's is another.
        pid = self.repo / ".git" / "dispatch.pid"
        args = ["bash", "-c", 'echo $$ > "$0" && exec bash sh/dispatch.sh "$@"', pid, *args]
        with subprocess.Popen(
            args, cwd=self.repo, env=self.env, stdin=NO_INPUT, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        ) as proc:
            try:
                stdout, stderr = proc.communicate(timeout=timeout)
            except subprocess.TimeoutExpired:
                # Its TERM trap ends each lane's process group, which job control set apart.
                subprocess.run(["bash", "-c", f"kill -TERM {pid.read_text().strip()}"], check=True)
                proc.communicate(timeout=30)
                raise
        return subprocess.CompletedProcess(args, proc.returncode, stdout, stderr)

    def run_ffi(self, tests, exports):
        # ffi's lane: `just ffi moq-c ...` for its exports, then
        # `just ffi test` for its tests, through a `just` that runs scripts instead.
        self.write("tests.sh", tests)
        self.write("exports.sh", exports)
        self.write(
            "bin/just",
            '#!/usr/bin/env bash\nif [ "$*" = "ffi test" ]; then exec bash tests.sh; fi\nexec bash exports.sh "$@"\n',
        )
        return self.dispatch("test", "--only=ffi")

    def refusals(self, result):
        return [line for line in result.stderr.splitlines() if line.startswith("==> refused")]

    def test_ffi_s_exports_and_tests_take_turns_in_one_lane(self):
        # At once, each could hold what the other waits for.
        result = self.run_ffi("echo tests ok\n", 'echo exports "$*"\n')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.splitlines(), ["[ffi] exports ffi moq-c --check-surface", "[ffi] tests ok"])
        self.assertEqual(self.refusals(result), [])

    def test_ts_runs_interop_s_test_when_both_are_selected(self):
        # ts's suite leaves out the flate test that interop runs alone, but for when both run.
        self.write("bin/just", '#!/usr/bin/env bash\necho "$*"\n')
        for only, expected in (
            ("interop", ["[interop] ts test --test fixtures -- --exact flate"]),
            ("ts", ["[ts] ts moq", "[ts] ts test -E not (binary(fixtures) & test(=flate))"]),
            ("interop,ts", ["[ts] ts moq", "[ts] ts test"]),
        ):
            with self.subTest(only=only):
                result = self.dispatch("test", f"--only={only}")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout.splitlines(), expected)

    def test_a_lane_fails_at_any_of_its_commands(self):
        for tests, exports in (("exit 4", "echo exports ok"), ("echo tests ok", "exit 4")):
            with self.subTest(tests=tests, exports=exports):
                result = self.run_ffi(f"echo tests ran\n{tests}\n", f"echo exports ran\n{exports}\n")
                self.assertEqual(result.returncode, 4, result.stderr)
                self.assertIn("test ffi failed with 4", result.stderr)
                # Neither's failure hides the other's verdict.
                self.assertIn("[ffi] exports ran", result.stdout)
                self.assertIn("[ffi] tests ran", result.stdout)

    def test_a_failed_lane_waits_for_the_others(self):
        self.remote()
        # The first lane ends only once the second has failed and exited.
        self.write(
            "slow.sh",
            "while [ ! -s failed ]; do sleep 0.1; done\n"
            "while kill -0 $(cat failed) 2>/dev/null; do sleep 0.1; done\n"
            "echo ok\ntouch finished\n",
        )
        self.write("fails.sh", "echo $$ > failed\nexit 4\n")
        self.stub({"test_package": "bash slow.sh", "test_package_semver": "bash fails.sh"})
        result = self.dispatch("test", "--only=package")
        self.assertEqual(result.returncode, 4, result.stderr)
        self.assertIn("test package_semver failed with 4", result.stderr)
        self.assertIn("[package] ok", result.stdout)
        self.assertTrue((self.repo / "finished").exists(), "the dispatcher returned before the slow lane ended")

    def test_a_refused_test_runs_the_rest_and_exits_3(self):
        self.host("Linux aarch64")
        self.bound()
        result = self.run_ffi("echo tests ok\n", 'echo exports "$*"\n')
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertEqual(result.stdout.splitlines(), ["[ffi] exports ffi moq-c --check-surface", "[ffi] tests ok"])
        self.assertEqual(self.refusals(result), AARCH64)

    def test_a_failure_beside_a_refusal_keeps_its_status(self):
        self.host("Linux aarch64")
        self.bound()
        result = self.run_ffi("exit 4\n", "echo exports ok\n")
        self.assertEqual(result.returncode, 4, result.stderr)
        self.assertEqual(self.refusals(result), AARCH64, result.stderr)

    def test_a_failure_s_own_3_is_no_refusal(self):
        result = self.run_ffi("exit 3\n", "echo exports ok\n")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("test ffi failed with 3", result.stderr)

    def test_a_refused_lane_never_runs(self):
        # The driver's lane needs a command this host lacks, and would fail if it ran.
        script = self.repo / "sh/dispatch.sh"
        text = script.read_text()
        lane = "test_driver() { just driver test; }\n"
        self.assertIn(lane, text)
        script.write_text(text.replace(lane, "needs test_driver rust2-no-such-command\ntest_driver() { exit 1; }\n"), newline="\n")
        result = self.dispatch("test", "--only=driver")
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertNotIn("==> test", result.stderr)
        self.assertEqual(self.refusals(result), ["==> refused test driver: needs rust2-no-such-command, which is not on PATH"])
        # The refusals are the run's last lines.
        self.assertEqual(result.stderr.splitlines()[-2:-1], self.refusals(result))

    def test_an_unset_variable_refuses_what_needs_it(self):
        # The driver's lane needs a variable naming a fetched path, and would fail if it ran.
        script = self.repo / "sh/dispatch.sh"
        text = script.read_text()
        lane = "test_driver() { just driver test; }\n"
        self.assertIn(lane, text)
        script.write_text(text.replace(lane, "needs test_driver env=RUST2_FETCHED\ntest_driver() { exit 4; }\n"), newline="\n")
        for value, status, refusals in (
            (None, 3, ["==> refused test driver: needs $RUST2_FETCHED, which is not set"]),
            ("", 3, ["==> refused test driver: needs $RUST2_FETCHED, which is not set"]),
            ("/nix/store/fetched", 4, []),
        ):
            with self.subTest(value=value):
                self.env.pop("RUST2_FETCHED", None)
                if value is not None:
                    self.env["RUST2_FETCHED"] = value
                result = self.dispatch("test", "--only=driver")
                self.assertEqual(result.returncode, status, result.stderr)
                self.assertEqual(self.refusals(result), refusals)

    def namespace_probe(self, unshare="None", limit=1, mapping="None"):
        probe = DISPATCH.with_name("userns.py").read_text()
        self.write("sh/userns.py", f"""
import errno
import os
from pathlib import Path
from unittest.mock import Mock
os.getuid = os.getgid = lambda: 1000
os.CLONE_NEWUSER, os.CLONE_NEWNS = 1, 2
os.unshare = Mock(side_effect={unshare})
Path.read_text = Mock(return_value="{limit}")
Path.write_text = Mock(side_effect={mapping})
""" + probe)

    def test_disabled_namespaces_are_distinct_from_probe_errors(self):
        for error, limit, status in (("EINVAL", 1, 0), ("ENOSPC", 0, 0), ("ENOSPC", 1, 1), ("EIO", 0, 1)):
            with self.subTest(error=error, limit=limit):
                self.namespace_probe(f"OSError(errno.{error}, 'unshare')", limit)
                result = self.dispatch("refused", "test_vango")
                self.assertEqual(result.returncode, status, result.stderr)
                self.assertEqual(len(result.stdout.splitlines()), 0 if status else USERNS)

    def test_a_denied_user_namespace_refuses_what_needs_it(self):
        # Let unshare succeed but deny uid_map, as AppArmor does on Ubuntu.
        self.namespace_probe(mapping="PermissionError")
        result = self.dispatch("refused", "test_vango")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(result.stdout.splitlines()), USERNS)
        self.assertIn("affected_unified_tests\t", result.stdout)
        self.assertIn("affected_selection_modes\t", result.stdout)
        self.assertIn("affected_finalizers\t", result.stdout)
        self.assertIn(
            "trace::test::mounted_reads_and_directory_descriptors_name_the_host\t"
            "needs unprivileged user namespaces, which this host denies\n",
            result.stdout,
        )
        self.write("bin/just", "#!/usr/bin/env bash\necho ran\n")
        result = self.dispatch("test", "--only=vango")
        self.assertEqual(result.returncode, 3, result.stderr)
        self.assertEqual(len(self.refusals(result)), USERNS)
        self.assertIn("[vango] ran", result.stdout)
        self.host("Darwin arm64")
        self.assertEqual(self.dispatch("refused", "test_vango").stdout, "")
        self.host("Linux x86_64")
        self.namespace_probe()
        result = self.dispatch("refused", "test_vango")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "")

    def test_a_broken_probe_is_no_refusal(self):
        for error in ("raise OSError('probe failed')", "raise SystemExit(127)"):
            with self.subTest(error=error):
                self.write("sh/userns.py", error)
                result = self.dispatch("test", "--only=vango")
                self.assertIn(result.returncode, (1, 127), result.stderr)
                self.assertEqual(self.refusals(result), [])
                self.assertNotIn("==> test vango", result.stderr)

    def test_a_refusal_after_a_failed_module_is_still_named(self):
        # The lint fails at its first step, so the run ends before ffi's lanes start.
        self.host("Linux aarch64")
        self.bound()
        self.write("bin/actionlint", "#!/usr/bin/env bash\nexit 5\n")
        # The lint's own needs, which this host may lack, are met.
        for tool in ("nixfmt", "nix"):
            self.write(f"bin/{tool}", "#!/usr/bin/env bash\n")
        result = self.dispatch("ci", "--only=lint,ffi")
        self.assertEqual(result.returncode, 5, result.stderr)
        self.assertIn("==> check lint failed with 5", result.stderr)
        self.assertNotIn("==> test", result.stderr)
        self.assertEqual(self.refusals(result), AARCH64)

    def test_a_lane_s_recipe_reads_the_tests_it_leaves_out(self):
        # `just ffi test` leaves out what `just ci` refuses, from the same declaration.
        self.bound()
        for host, expected in (
            ("Linux x86_64", ""),
            ("Linux aarch64", "api_bound\truns only on Linux x86_64, not Linux aarch64\n"),
        ):
            with self.subTest(host=host):
                self.host(host)
                result = self.dispatch("refused", "test_ffi")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, expected)
        for args in (["refused"], ["refused", "check_lint"], ["refused", "test_ffi", "extra"]):
            with self.subTest(args=args):
                self.assertEqual(self.dispatch(*args).returncode, 2)

    def stub(self, lanes):
        """Replace each lane's body in the scratch repository's dispatcher."""
        script = self.repo / "sh/dispatch.sh"
        text = script.read_text()
        for lane, body in lanes.items():
            text, count = re.subn(rf"^{lane}\(\) \{{[^\n]*\}}$|^{lane}\(\) \{{.*?^\}}$", f"{lane}() {{ {body}; }}", text, count=1,
                                  flags=re.M | re.S)
            self.assertEqual(count, 1, lane)
        script.write_text(text, newline="\n")

    def remote(self):
        """Make `origin` a bare repository whose release branch is a commit, held here as
        origin/release, and stub the freeze lanes to name the commit they would compare with."""
        # TemporaryDirectory clears Git's read-only object bits on Windows.
        origin = Path(self.enterContext(tempfile.TemporaryDirectory())) / "origin.git"
        subprocess.run(["git", "init", "-q", "--bare", origin], env=self.env, check=True)
        self.git("remote", "add", "origin", str(origin))
        self.git("push", "-q", "origin", "HEAD:refs/heads/release")
        self.git("fetch", "-q", "origin", "release")
        self.stub({
            "test_package": 'echo "package $(git rev-parse "$release")"',
            "test_package_std": ":",
            "test_package_semver": ":",
        })
        self.write("bin/just", "#!/usr/bin/env bash\n")
        return origin

    def advance_release(self, origin):
        """Commit on the remote's release branch, from another clone, and return its id."""
        other = origin.parent / "other"
        subprocess.run(["git", "clone", "-q", "--branch", "release", origin, other], env=self.env, check=True)
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "next"],
                       cwd=other, env=self.env, check=True)
        subprocess.run(["git", "push", "-q", "origin", "release"], cwd=other, env=self.env, check=True)
        return subprocess.run(["git", "rev-parse", "HEAD"], cwd=other, env=self.env, text=True, capture_output=True, check=True).stdout.strip()

    def test_the_freeze_checks_against_a_fresh_release(self):
        origin = self.remote()
        stale = self.git("rev-parse", "origin/release")
        fresh = self.advance_release(origin)
        self.assertNotEqual(stale, fresh)
        self.git("update-ref", "refs/remotes/origin/release", stale)
        result = self.dispatch("test", "--only=package")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), f"[package] package {fresh}")
        self.assertNotIn("warning", result.stderr)

    def test_an_unreachable_remote_leaves_the_held_release_with_a_warning(self):
        origin = self.remote()
        held = self.git("rev-parse", "origin/release")
        origin.rename(origin.with_name("offline.git"))
        result = self.dispatch("test", "--only=package")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"package {held}", result.stdout)
        self.assertIn("warning: fetching origin/release failed", result.stderr)

    def test_an_unreachable_remote_without_release_fails(self):
        origin = self.remote()
        self.git("update-ref", "-d", "refs/remotes/origin/release")
        origin.rename(origin.with_name("offline.git"))
        result = self.dispatch("test", "--only=package")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("origin/release is neither fetched nor held", result.stderr)

    def test_windows_runs_only_within_the_mise_pins(self):
        self.host("MINGW64_NT-10.0-26300 x86_64")
        self.env.pop("RUST2_TOOLS", None)
        result = self.dispatch("test", "--only=ffi")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("mise exec -- quest gate just ci", result.stderr)
        # Selection needs no tools.
        result = self.dispatch("ci", "--all", "--query")
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
