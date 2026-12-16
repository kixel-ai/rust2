#!/usr/bin/env python3
"""Check bench/build/vango-parity.py fails on every way `cargo test` and `vango test` can disagree."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("parity", Path(__file__).with_name("vango-parity.py"))
parity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(parity)


def log(*targets):
    """A tool's log: each target is (header, [(test, outcome)...]) with a `Doc-tests` or `Running` header."""
    lines = []
    for header, tests in targets:
        lines.append(header if header.startswith("   Doc-tests") else f"     Running {header} (/t/x-1)")
        lines.append(f"running {len(tests)} tests")
        lines += [f"test {name} ... {outcome}" for name, outcome in tests]
        count = [sum(o == outcome for _, o in tests) for outcome in ("ok", "FAILED", "ignored")]
        lines.append("test result: ok. {} passed; {} failed; {} ignored;".format(*count))
    return "\n".join(lines)


ALL_OK = (("unittests src/lib.rs", [("a", "ok"), ("b", "ignored")]), ("tests/x.rs", [("c", "ok")]))


class ParityTests(unittest.TestCase):
    def check(self, cargo_log, cargo_status, vango_log, vango_status):
        with tempfile.TemporaryDirectory() as temp:
            lines, same = parity.compare(cargo_log, cargo_status, vango_log, vango_status, f"{temp}/parity.diff")
        return same, "\n".join(lines)

    def test_equal_runs_pass(self):
        same, out = self.check(log(*ALL_OK), 0, log(*ALL_OK), 0)
        self.assertTrue(same, out)

    def test_the_same_failing_test_in_both_passes_despite_each_tools_exit_code(self):
        failing = (("unittests src/lib.rs", [("a", "FAILED")]),)
        same, out = self.check(log(*failing), 101, log(*failing), 1)
        self.assertTrue(same, out)

    def test_shim_uses_cargos_failure_status(self):
        failing = log(("tests/x.rs", [("a", "FAILED")]))
        with tempfile.TemporaryDirectory() as temp:
            out, same = parity.compare(failing, 101, failing, 101, f"{temp}/d", ("cargo", "shim"))
        self.assertTrue(same, out)

    def test_two_empty_logs_fail(self):
        same, out = self.check("", 0, "", 0)
        self.assertFalse(same)
        self.assertIn("cargo ran no tests", out)
        self.assertIn("vango ran no tests", out)

    def test_a_signal_exit_fails_even_with_equal_logs(self):
        same, out = self.check(log(*ALL_OK), 0, log(*ALL_OK), 139)
        self.assertFalse(same)
        self.assertIn("vango exited 139", out)

    def test_a_target_that_dies_mid_run_fails(self):
        dead = log(*ALL_OK)
        dead = dead[: dead.rindex("test result:")]
        same, out = self.check(dead, 101, log(*ALL_OK), 1)
        self.assertFalse(same)
        self.assertIn("never printed `test result:`", out)

    def test_diverging_exit_statuses_fail(self):
        same, out = self.check(log(*ALL_OK), 0, log(*ALL_OK), 1)
        self.assertFalse(same)
        self.assertIn("exit statuses differ", out)

    def test_swapped_outcomes_between_same_named_tests_in_different_targets_fail(self):
        one = (("unittests src/lib.rs", [("it_works", "ok")]), ("tests/x.rs", [("it_works", "FAILED")]))
        other = (("unittests src/lib.rs", [("it_works", "FAILED")]), ("tests/x.rs", [("it_works", "ok")]))
        same, out = self.check(log(*one), 101, log(*other), 1)
        self.assertFalse(same)
        self.assertIn("outcomes differ", out)

    def test_the_same_test_swapped_between_packages_fails(self):
        one = (("unittests src/lib.rs", [("t", "ok")]), ("unittests src/lib.rs", [("t", "FAILED")]))
        other = (("unittests src/lib.rs", [("t", "FAILED")]), ("unittests src/lib.rs", [("t", "ok")]))
        same, out = self.check(log(*one), 101, log(*other), 1)
        self.assertFalse(same)
        self.assertIn("outcomes differ", out)

    def test_doctests_are_keyed_by_package(self):
        one = (("   Doc-tests foo", [("src/lib.rs - f (line 1)", "ok")]),)
        other = (("   Doc-tests bar", [("src/lib.rs - f (line 1)", "ok")]),)
        same, _ = self.check(log(*one), 0, log(*other), 0)
        self.assertFalse(same)

    def test_a_test_line_garbled_by_a_childs_output_fails_loudly(self):
        garbled = log(*ALL_OK).replace("test c ... ok", "test c ...     Blockingok waiting for lock")
        same, out = self.check(garbled, 0, log(*ALL_OK), 0)
        self.assertFalse(same)
        self.assertIn("cargo: tests/x.rs #1 reported (1, 0, 0) passed/failed/ignored but its lines parse to (0, 0, 0)", out)

    def test_two_runs_of_vango_take_vangos_exit_codes_and_names(self):
        with tempfile.TemporaryDirectory() as temp:
            out, ok = parity.compare(log(*ALL_OK), 0, log(*ALL_OK), 101, f"{temp}/d", ("unified", "per-target"))
        self.assertFalse(ok)
        self.assertIn("per-target exited 101", "\n".join(out))

    def test_a_target_with_several_summaries_passes(self):
        two = "\n".join(
            [
                "   Doc-tests kio",
                "running 1 test",
                "test src/lib.rs - a (line 1) ... ok",
                "test result: ok. 1 passed; 0 failed; 0 ignored;",
                "running 1 test",
                "test src/lib.rs - b (line 2) - compile fail ... ok",
                "test result: ok. 1 passed; 0 failed; 0 ignored;",
            ]
        )
        same, out = self.check(two, 0, two, 0)
        self.assertTrue(same, out)

    def test_a_second_summary_section_that_dies_before_any_outcome_fails(self):
        dead = "\n".join(
            [
                "   Doc-tests kio",
                "running 1 test",
                "test src/lib.rs - a (line 1) ... ok",
                "test result: ok. 1 passed; 0 failed; 0 ignored;",
                "running 1 test",
            ]
        )
        same, out = self.check(dead, 101, dead, 1)
        self.assertFalse(same)
        self.assertIn("cargo: doc-tests kio #1 never printed `test result:`", out)

    def test_a_test_outside_any_target_fails(self):
        same, out = self.check("test a ... ok", 0, log(*ALL_OK), 0)
        self.assertFalse(same)
        self.assertIn("outside any target", out)


if __name__ == "__main__":
    unittest.main()
