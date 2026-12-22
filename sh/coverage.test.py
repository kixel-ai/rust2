#!/usr/bin/env python3
"""Check sh/coverage.py's reading of strace's output and its holes against a stand-in map."""

import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("coverage", Path(__file__).with_name("coverage.py"))
coverage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coverage)


def traced(text):
    return coverage.events(text.strip().splitlines())


class ReadTests(unittest.TestCase):
    def test_paths_resolve_against_each_process_working_directory(self):
        traces = {
            # The first process names a path relative to the directory strace decoded, then
            # makes a child before and after changing to `ffi`.
            10: traced(r'''
openat(AT_FDCWD</repo>, "flake.nix", O_RDONLY) = 3</repo/flake.nix>
clone(child_stack=NULL, flags=CLONE_CHILD_CLEARTID|SIGCHLD) = 11
chdir("ffi") = 0
vfork() = 12
access("missing", F_OK) = -1 ENOENT (No such file or directory)
'''),
            # A child names a relative path with no directory decoded: its parent's at its making.
            11: traced(r'''
stat("sh/dispatch.sh", {st_mode=S_IFREG|0755, ...}) = 0
'''),
            12: traced(r'''
execve("release/build.sh", ["release/build.sh"], 0x7ffd /* 3 vars */) = 0
newfstatat(3</repo/ffi/src>, "lib.rs", {st_mode=S_IFREG|0644, ...}, 0) = 0
'''),
        }
        self.assertEqual(coverage.resolve(traces), {
            "/repo/flake.nix": True,
            "/repo/sh/dispatch.sh": False,
            "/repo/ffi/missing": False,
            "/repo/ffi/release/build.sh": False,
            "/repo/ffi/src/lib.rs": False,
        })

    def test_a_returned_descriptor_names_what_a_link_opened(self):
        evs = traced(r'''
openat(AT_FDCWD</repo/ffi>, "rust-toolchain.toml", O_RDONLY) = 3</repo/ts/rust-toolchain.toml>
''')
        self.assertEqual(coverage.resolve({1: evs}),
                         {"/repo/ffi/rust-toolchain.toml": True, "/repo/ts/rust-toolchain.toml": True})

    def test_a_failed_open_only_looked_at_its_path(self):
        evs = traced(r'''
openat(AT_FDCWD</repo>, "ffi/benches", O_RDONLY|O_NONBLOCK|O_CLOEXEC|O_DIRECTORY) = -1 ENOENT (No such file or directory)
open("ffi/examples", O_RDONLY) = -1 ENOENT (No such file or directory)
open("ffi/locked", O_RDONLY) = -1 EACCES (Permission denied)
''')
        self.assertEqual(coverage.resolve({1: evs}),
                         {"/repo/ffi/benches": False, "/repo/ffi/examples": False, "/repo/ffi/locked": True})

    def test_escaped_paths(self):
        self.assertEqual(coverage.unescape(r'a\"b\\c\x41\101\n'), 'a"b\\cAA\n')

    def test_a_process_its_maker_never_returned_from_still_counts(self):
        traces = {
            1: traced(r'''
execve("/repo/run", ["/repo/run"], 0x7ffd /* 3 vars */) = 0
clone3({flags=CLONE_VM|CLONE_THREAD, exit_signal=0} <unfinished ...>) = ?
'''),
            2: traced(r'''
stat("/repo/a", 0) = 0
openat(AT_FDCWD</repo/ffi>, "b", O_RDONLY) = 3</repo/ffi/b>
stat("c", 0) = 0
clone(child_stack=NULL, flags=SIGCHLD) = 3
'''),
            3: traced('stat("d", 0) = 0'),
        }
        self.assertEqual(coverage.resolve(traces), {
            "/repo/run": False,
            "/repo/a": False,
            "/repo/ffi/b": True,
            "/repo/ffi/c": False,
            "/repo/ffi/d": False,
        })

    def test_a_relative_path_in_an_unknown_directory_fails(self):
        for line in ('stat("b", 0) = 0', 'chdir("b") = 0'):
            with self.subTest(line), self.assertRaisesRegex(coverage.Unresolved, "process 2 named b"):
                coverage.resolve({1: traced('stat("/repo/a", 0) = 0'), 2: traced(line)})

    def test_an_absolute_chdir_makes_the_directory_known(self):
        evs = traced('chdir("/repo/ffi") = 0\nstat("b", 0) = 0')
        self.assertEqual(coverage.resolve({1: evs}), {"/repo/ffi/b": False})

    def test_an_empty_trace_fails(self):
        with self.assertRaises(coverage.Unresolved):
            coverage.resolve({1: traced("???()  = ?")})

    def test_a_process_that_named_nothing_is_skipped(self):
        evs = traced('stat("/repo/a", 0) = 0')
        self.assertEqual(coverage.resolve({1: evs, 2: traced("???()  = ?"), 3: []}), {"/repo/a": False})


class SourceTests(unittest.TestCase):
    def test_a_directory_counts_only_when_listed(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / "ffi" / "release").mkdir(parents=True)
            (root / "ffi" / "target").mkdir()
            (root / ".gitignore").write_text("target\n")
            paths = {
                f"{root}/ffi": False,
                f"{root}/ffi/release": True,
                f"{root}/ffi/target/x": True,
                f"{root}/ffi/missing": False,
                f"{root}/.git/HEAD": True,
                "/elsewhere": True,
            }
            self.assertEqual(coverage.sources(paths, root), {"ffi/release": True, "ffi/missing": False})


class HoleTests(unittest.TestCase):
    def test_a_path_whose_diff_skips_the_module_is_a_hole(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "ffi" / "release").mkdir(parents=True)
            (root / "ffi" / "src.rs").write_text("")
            # A stand-in map: ffi/release/ selects only `release`, the rest of ffi/ `ffi`, and
            # ts/'s files `ts` but for their addition, which reaches `ffi` too.
            def select(change, _root):
                status, _, path = change.rpartition("\t")
                if path.startswith("ffi/release/"):
                    return {"release"}
                if path.startswith("ts/"):
                    return {"ts", "ffi"} if status == "A" else {"ts"}
                return {"ffi"}
            paths = {
                "ffi/src.rs": True,
                "ffi/release": True,
                "ffi/release/package.py": True,
                # Only looked at, as cargo looks for a member's crate root.
                "ts/lib.rs": False,
                "ts/opened.rs": True,
            }
            found = coverage.holes("ffi", paths, root, select)
            self.assertEqual(found, [
                ("ffi/release", "A\tffi/release/coverage-probe"),
                ("ffi/release/package.py", "ffi/release/package.py"),
                ("ts/opened.rs", "ts/opened.rs"),
            ])


if __name__ == "__main__":
    unittest.main()
