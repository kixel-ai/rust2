#!/usr/bin/env python3
"""Check bench/build/vango-parity.py fails on every way `cargo test` and `vango test` can disagree."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("parity", Path(__file__).with_name("vango-parity.py"))
parity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(parity)

# A workspace root holding packages `a` and `b`, which vango's absolute paths are relative to.
TEMP = tempfile.TemporaryDirectory()
SRC = Path(TEMP.name)
for package in ("a", "b"):
    (SRC / package).mkdir()
    (SRC / package / "Cargo.toml").touch()


def cargo(*targets):
    """A cargo log: each target is (header, [(test, outcome)...]) or that and its package, `a` by default.
    Cargo prints a path relative to the target's package."""
    return render(targets, lambda header, package: f"     Running {header} (target/debug/deps/x-1)")


def vango(*targets):
    """The same log as vango prints it, with the target's absolute path."""
    return render(
        targets,
        lambda header, package: f"     Running {SRC}/{package}/{header.removeprefix('unittests ')} (/t/x)",
    )


def render(targets, running):
    lines = []
    for header, tests, *package in targets:
        lines.append(header if header.startswith("   Doc-tests") else running(header, *package or ["a"]))
        lines.append(f"running {len(tests)} tests")
        lines += [f"test {name} ... {outcome}" for name, outcome in tests]
        lines.append("test result: ok. 0 passed; 0 failed")
    return "\n".join(lines)


ALL_OK = (("unittests src/lib.rs", [("a", "ok"), ("b", "ignored")]), ("tests/x.rs", [("c", "ok")]))


class ParityTests(unittest.TestCase):
    def check(self, cargo_log, cargo_status, vango_log, vango_status):
        with tempfile.TemporaryDirectory() as temp:
            lines, same = parity.compare(SRC, cargo_log, cargo_status, vango_log, vango_status, f"{temp}/parity.diff")
        return same, "\n".join(lines)

    def test_equal_runs_pass(self):
        same, out = self.check(cargo(*ALL_OK), 0, vango(*ALL_OK), 0)
        self.assertTrue(same, out)

    def test_the_same_failing_test_in_both_passes_despite_each_tools_exit_code(self):
        failing = (("unittests src/lib.rs", [("a", "FAILED")]),)
        same, out = self.check(cargo(*failing), 101, vango(*failing), 1)
        self.assertTrue(same, out)

    def test_two_empty_logs_fail(self):
        same, out = self.check("", 0, "", 0)
        self.assertFalse(same)
        self.assertIn("cargo ran no tests", out)
        self.assertIn("vango ran no tests", out)

    def test_a_crash_that_both_runs_share_fails(self):
        same, out = self.check("error: could not compile", 101, "error: could not compile", 1)
        self.assertFalse(same)
        self.assertIn("ran no tests", out)

    def test_a_signal_exit_fails_even_with_equal_logs(self):
        same, out = self.check(cargo(*ALL_OK), 0, vango(*ALL_OK), 139)
        self.assertFalse(same)
        self.assertIn("vango exited 139", out)

    def test_a_target_that_dies_mid_run_fails(self):
        log = cargo(*ALL_OK)
        log = log[: log.rindex("test result:")]
        same, out = self.check(log, 101, vango(*ALL_OK), 1)
        self.assertFalse(same)
        self.assertIn("never printed `test result:`", out)

    def test_diverging_exit_statuses_fail(self):
        same, out = self.check(cargo(*ALL_OK), 0, vango(*ALL_OK), 1)
        self.assertFalse(same)
        self.assertIn("exit statuses differ", out)

    def test_swapped_outcomes_between_same_named_tests_in_different_targets_fail(self):
        one = (("unittests src/lib.rs", [("it_works", "ok")]), ("tests/x.rs", [("it_works", "FAILED")]))
        other = (("unittests src/lib.rs", [("it_works", "FAILED")]), ("tests/x.rs", [("it_works", "ok")]))
        same, out = self.check(cargo(*one), 101, vango(*other), 1)
        self.assertFalse(same)
        self.assertIn("outcomes differ", out)

    def test_a_test_missing_from_one_target_fails_even_when_another_target_has_it(self):
        full = (("unittests src/lib.rs", [("a", "ok")]), ("tests/x.rs", [("a", "ok")]))
        short = (("unittests src/lib.rs", [("a", "ok")]), ("tests/x.rs", []))
        same, _ = self.check(cargo(*full), 0, vango(*short), 0)
        self.assertFalse(same)

    def test_doctests_are_keyed_by_package(self):
        one = (("   Doc-tests foo", [("src/lib.rs - f (line 1)", "ok")]),)
        other = (("   Doc-tests bar", [("src/lib.rs - f (line 1)", "ok")]),)
        same, _ = self.check(cargo(*one), 0, vango(*other), 0)
        self.assertFalse(same)

    def test_the_same_test_swapped_between_packages_fails(self):
        one = (("unittests src/lib.rs", [("t", "ok")], "a"), ("unittests src/lib.rs", [("t", "FAILED")], "b"))
        other = (("unittests src/lib.rs", [("t", "FAILED")], "a"), ("unittests src/lib.rs", [("t", "ok")], "b"))
        same, out = self.check(cargo(*one), 101, vango(*other), 1)
        self.assertFalse(same)
        self.assertIn("outcomes differ", out)

    def test_equal_packages_with_the_same_target_paths_pass(self):
        both = (("unittests src/lib.rs", [("t", "ok")], "a"), ("unittests src/lib.rs", [("t", "ok")], "b"))
        same, out = self.check(cargo(*both), 0, vango(*both), 0)
        self.assertTrue(same, out)

    def test_a_childs_output_inside_the_outcome_still_reads_as_the_outcome(self):
        log = cargo(*ALL_OK).replace("test c ... ok", "test c ...     Blockingok waiting for file lock")
        same, out = self.check(log, 0, vango(*ALL_OK), 0)
        self.assertTrue(same, out)

    def test_a_test_outside_any_target_fails(self):
        same, out = self.check("test a ... ok", 0, cargo(*ALL_OK), 0)
        self.assertFalse(same)
        self.assertIn("outside any target", out)


def tearDownModule():
    TEMP.cleanup()


if __name__ == "__main__":
    unittest.main()
