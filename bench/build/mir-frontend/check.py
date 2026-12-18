"""Check the resident prototype and reproduce its proc-macro counterexample."""
import os
import runpy
import subprocess
import unittest

from run import CLIENT, DRIVER, HERE, ROOT, VANGO, worker

suite = runpy.run_path(str(HERE.parent / "mir-vm.test.py"))
Integration = suite["Integration"]
SOURCE = suite["SOURCE"]


class Resident(Integration):
    vm = CLIENT
    vango = VANGO

    def test_invalidations(self):
        with worker(self.env, min(os.sched_getaffinity(0))):
            args = ("--mir", "selected")
            self.assertIn("tier=mir pass tests=1", self.check_vm(*args))
            self.write("app/src/lib.rs", SOURCE.replace("middle::answer(), 42", "middle::answer(), 41"))
            self.assertIn("tier=mir fail tests=1", self.check_vm(*args, ok=False))
            alias = (ROOT / "nightly/driver/vm/tests/fixture/alias.rs").read_text()
            self.write("app/src/lib.rs", SOURCE + alias)
            error = self.check_vm(*args, ok=False)
            self.assertIn("E0499", error)
            self.assertNotIn("guest executed", error)
            self.write("app/src/lib.rs", SOURCE)
            self.assertIn("tier=mir pass tests=1", self.check_vm(*args))
            self.test_analysis_and_diagnostic_replay()
            self.write("app/src/lib.rs", SOURCE)
            self.test_graph()

    def test_counterexample(self):
        # No intervening build-script edit to re-exec the worker. Ensure the
        # same edit really fails both natively and with a fresh checked driver.
        with worker(self.env, min(os.sched_getaffinity(0))):
            args = ("--mir", "selected")
            self.assertIn("tier=mir pass tests=1", self.check_vm(*args))
            changed = suite["MACRO"].replace("42", "41").replace("macro output", "new expansion")
            self.write("derive/src/lib.rs", changed)
            native = subprocess.run(["cargo", "test", "--locked", "-p", "app", "--lib", "selected"],
                                    cwd=self.root, env=self.env, text=True, capture_output=True)
            self.assertNotEqual(native.returncode, 0)
            self.assertIn("test selected ... FAILED", native.stdout)
            fresh = self.check_vm(*args, ok=False, PATH=str(DRIVER.parent) + ":" + self.env["PATH"],
                                  CARGO_TARGET_DIR=str(self.root / "fresh"))
            self.assertIn("tier=mir fail tests=1", fresh)
            self.assertIn("new expansion", fresh)
            stale = self.check_vm(*args)
            self.assertIn("macro output", stale)
            self.assertNotIn("new expansion", stale)
            self.assertIn("guest executed", stale)
            self.assertIn("tier=mir pass tests=1", stale)
            print("parity failures=1 (resident passed a stale macro, Cargo and one-shot failed)")


if __name__ == "__main__":
    unittest.main(defaultTest=["Resident.test_invalidations", "Resident.test_counterexample"])
