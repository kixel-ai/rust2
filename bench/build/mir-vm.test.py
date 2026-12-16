"""End-to-end VM checks against the two release binaries used by mir-vm.py."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
VM = ROOT / "nightly/target/release/rust2-vm"
VANGO = ROOT / "target/release/vango"
SOURCE = """
#[test] fn selected() {
    print!("guest executed");
    assert_eq!(middle::answer(), 42);
    assert_eq!(include_str!("input"), env!("VALUE"));
    assert_eq!(env!("SCRIPT"), "x");
    assert_eq!(derive::answer!(), 42);
    assert!(!cfg!(feature="changed"));
}
#[test] fn other() { panic!() }
"""
MACRO = """
extern crate proc_macro;
#[proc_macro]
pub fn answer(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    println!("macro output");
    "42".parse().unwrap()
}
"""
SCRIPT = 'fn main() { println!("cargo:rustc-env=SCRIPT=x"); }'


class Integration(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = dict(os.environ, VALUE="x", PATH=str(self.root) + os.pathsep + os.environ["PATH"])
        for key in ["CARGO_TARGET_DIR", "CARGO_BUILD_WARNINGS", "RUSTC_WORKSPACE_WRAPPER", "RUSTFLAGS",
                    "CARGO_ENCODED_RUSTFLAGS"]:
            self.env.pop(key, None)
        shutil.copy(VM, self.root / VM.name)
        self.cache = ["--no-cache"]
        self.write("Cargo.toml", '[workspace]\nmembers=["app","middle","hub","derive","side"]\nresolver="3"')
        for name, deps, source in [
            ("app", '[features]\nchanged=[]\n[dependencies]\nmiddle={path="../middle"}\n'
                    'derive={path="../derive"}\nside={path="../side"}', SOURCE),
            ("derive", "[lib]\nproc-macro=true", MACRO),
            ("middle", '[dependencies]\nhub={path="../hub"}', 'pub fn answer()->u8{hub::answer()}'),
            ("hub", "", 'mod part; pub use part::answer;'),
            ("side", "", 'pub fn unrelated(){}'),
        ]:
            self.write(f"{name}/Cargo.toml", f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n{deps}\n')
            self.write(f"{name}/src/lib.rs", source)
        self.write("app/build.rs", SCRIPT)
        self.write("app/src/input", "x")
        self.write("hub/src/part.rs", "pub fn answer()->u8{42}")
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.root, env=self.env, check=True)

    def write(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    def check_vm(self, *args, ok=True, **env):
        result = subprocess.run([VANGO, "test", *self.cache, "-p", "app", *args], cwd=self.root,
                                env=self.env | env, text=True, capture_output=True)
        text = result.stdout + result.stderr
        self.assertEqual(result.returncode, 0 if ok else 1, text)
        self.assertNotIn("internal compiler error", text)
        return text

    def test_tiers(self):
        self.assertIn("macro output", self.check_vm("--mir", "selected", "--json"))
        self.write("app/src/lib.rs", (ROOT / "nightly/driver/vm/tests/fixture/alias.rs").read_text())
        self.assertIn("tier=yolo pass tests=1", self.check_vm("--yolo"))
        for args in [("--yolo", "--prove"), ("--mir",)]:
            self.assertIn("E0499", self.check_vm(*args, ok=False))
        self.write("app/src/lib.rs", SOURCE + "\nfn unused() {}")
        self.assertIn("tier=yolo fail", self.check_vm("--yolo", "--prove", "other", ok=False))
        for args in [("--mir",), ("--yolo", "--prove")]:
            first = self.check_vm(*args, "selected")
            self.assertIn("tier=mir pass tests=1", first)
            self.assertIn("never used", first)
            images = self.images()
            second = self.check_vm(*args, "selected", "--deny-warnings", ok=False)
            self.assertIn("never used", second)
            self.assertIn("warnings are denied", second)
            self.assertEqual(second.count("guest executed"), 1)
            self.assertEqual(images, self.images())

    def images(self):
        # Retain open file descriptors so replacing an image cannot reuse its inode.
        images = {}
        for path in self.root.rglob("*.r2ir"):
            file = path.open("rb")
            self.addCleanup(file.close)
            images[path] = os.fstat(file.fileno()).st_ino
        self.assertTrue(images)
        return images

    def test_daemon(self):
        socket = self.root / "socket"
        self.cache = ["--socket", socket, "-v"]
        daemon = subprocess.Popen([VANGO.with_name("vangod"), "serve", "--socket", socket,
                                   "--directory", self.root / "store"], stdout=subprocess.PIPE, text=True)
        self.addCleanup(daemon.stdout.close)
        self.addCleanup(daemon.wait)
        self.addCleanup(daemon.terminate)
        self.assertEqual(daemon.stdout.readline(), "ready\n")
        self.write("app/src/lib.rs", SOURCE + "\nfn unused() {}")
        self.check_vm("--mir", "selected")
        self.write("app/src/lib.rs", SOURCE + "\nfn different() {}")
        self.check_vm("--mir", "selected")
        self.write("app/src/lib.rs", SOURCE + "\nfn unused() {}")
        restored = self.check_vm("--mir", "selected", "--deny-warnings", ok=False)
        self.assertIn("Cached compiling test", restored)
        self.assertIn("never used", restored)
        self.assertIn("warnings are denied", restored)
        self.assertEqual(restored.count("guest executed"), 1)

    def test_workspace(self):
        manifest = self.root / "derive/Cargo.toml"
        self.write("derive/Cargo.toml", manifest.read_text() + "test=false\n")
        for package in ("app", "side"):
            self.write(f"{package}/src/lib.rs", "#[test] fn same_name() {}")
        result = subprocess.run([VANGO, "test", "--no-cache", "--workspace", "--mir", "--json"],
                                cwd=self.root, env=self.env, text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        reports = [json.loads(line) for line in result.stdout.splitlines()]
        self.assertEqual(sorted((r["package"], r["target"]) for r in reports if r["tests"]),
                         [("app", "app"), ("side", "side")])

    def test_graph(self):
        args = ("--yolo", "selected")
        self.assertIn("tier=yolo pass tests=1", self.check_vm(*args))
        images = self.images()
        self.assertIn("guest executed", self.check_vm(*args))
        self.assertEqual(images, self.images())
        self.assertFalse(list(self.root.rglob("libhub*.rlib")))
        side = next(self.root.rglob("libside*.rmeta")).stat()
        self.write("hub/src/part.rs", "pub fn answer()->u8{41}")
        self.assertIn("tier=yolo fail", self.check_vm(*args, ok=False))
        self.assertEqual(next(self.root.rglob("libside*.rmeta")).stat().st_mtime_ns, side.st_mtime_ns)
        self.write("hub/src/part.rs", "pub fn answer()->u8{42}")
        self.check_vm(*args)
        self.write("hub/src/part/mod.rs", "")
        self.assertIn("E0761", self.check_vm(*args, ok=False))
        (self.root / "hub/src/part/mod.rs").unlink()
        self.check_vm(*args)
        (self.root / "hub/src/part.rs").unlink()
        self.assertIn("E0583", self.check_vm(*args, ok=False))
        self.write("hub/src/part.rs", "pub fn answer()->u8{42}")
        for name, original, changed in [
            ("app/src/lib.rs", SOURCE, SOURCE.replace("42", "41")),
            ("app/src/input", "x", "y"),
            ("app/build.rs", SCRIPT, SCRIPT.replace("SCRIPT=x", "SCRIPT=y")),
            ("derive/src/lib.rs", MACRO, MACRO.replace("42", "41")),
        ]:
            self.write(name, changed)
            self.assertIn("tier=yolo fail", self.check_vm(*args, ok=False))
            self.write(name, original)
            self.check_vm(*args)
        self.assertIn("tier=yolo fail", self.check_vm(*args, ok=False, VALUE="y"))
        self.assertIn("tier=yolo fail", self.check_vm(*args, "--features", "changed", ok=False))
        self.assertIn("tier=yolo fail", self.check_vm("--yolo", "other", ok=False))
        self.assertIn("pass tests=0", self.check_vm(*args, "--skip", "selected"))
        for name in ["Cargo.lock", "hub/Cargo.toml", "app/Cargo.toml", VM.name]:
            images = self.images()
            with (self.root / name).open("ab") as file:
                file.write(b"\n# changed\n")
            self.check_vm(*args)
            self.assertNotEqual(images, self.images(), name)


if __name__ == "__main__":
    unittest.main()
