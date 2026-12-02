"""std.py's verdicts on the checkout's rust2-std against what crates.io holds, with crates.io stubbed."""

import gzip
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("std", HERE / "std.py")
std = importlib.util.module_from_spec(spec)
spec.loader.exec_module(std)

MANIFEST = '[package]\nname = "rust2-std"\nversion = "{}"\n'


def crate(version, files):
    """A .crate as cargo packages `files`, with what cargo generates beside them."""
    files = {"Cargo.toml.orig": files["Cargo.toml"], **{k: v for k, v in files.items() if k != "Cargo.toml"},
             "Cargo.toml": b"# normalized", "Cargo.lock": b"# resolved", ".cargo_vcs_info.json": b"{}"}
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as tar:
        for path, body in files.items():
            info = tarfile.TarInfo(f"rust2-std-{version}/{path}")
            info.size = len(body)
            tar.addfile(info, io.BytesIO(body))
    return gzip.compress(out.getvalue())


class Check(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        std.CRATE = Path(self.dir.name)
        self.crates = {}

        def fetch(url):
            if url.startswith("https://index.crates.io/"):
                lines = [json.dumps({"vers": v}) for v in self.crates]
                return "\n".join(lines).encode() if lines else None
            version = url.rsplit(f"{std.NAME}-", 1)[1].removesuffix(".crate")
            return self.crates.get(version)
        std.fetch = fetch

    def write(self, version, abi=b"abi 1\n", lib=b"// lib\n"):
        files = {"Cargo.toml": MANIFEST.format(version).encode(), "abi.txt": abi, "lib.rs": lib}
        for path, body in files.items():
            (std.CRATE / path).write_bytes(body)
        return files

    def test_unpublished_crate_is_new(self):
        self.write("0.1.0")
        self.assertEqual(std.check(), "new")

    def test_same_contents_are_published(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        self.assertEqual(std.check(), "published")

    def test_changed_contents_need_a_version(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        self.write("0.1.0", lib=b"// changed\n")
        with self.assertRaisesRegex(SystemExit, r"other contents \(lib\.rs\): bump its version"):
            std.check()

    def test_new_version_keeping_the_abi_is_new(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        self.write("0.1.1", lib=b"// changed\n")
        self.assertEqual(std.check(), "new")

    def test_changed_abi_needs_a_minor_version(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        self.crates["0.1.1"] = crate("0.1.1", self.write("0.1.1"))
        self.write("0.1.2", abi=b"abi 1\nchanged\n")
        with self.assertRaisesRegex(SystemExit, r"changes abi\.txt from 0\.1\.1's.*bump ABI"):
            std.check()

    def test_new_minor_version_may_change_the_abi(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        self.write("0.2.0", abi=b"abi 2\n")
        self.assertEqual(std.check(), "new")

    def test_changed_contents_need_a_version_past_the_bases(self):
        # The base's version, which its publish may not have reached crates.io with yet.
        base = self.write("0.1.1")
        std.at = lambda ref: base if ref == "main" else None
        self.write("0.1.1", lib=b"// changed\n")
        with self.assertRaisesRegex(SystemExit, r"changes since main \(lib\.rs\) under its version there"):
            std.check("main")
        self.write("0.1.2", lib=b"// changed\n")
        self.assertEqual(std.check("main"), "new")

    def test_changed_abi_needs_a_minor_version_past_the_bases(self):
        # crates.io holds no 0.2.x yet, as while the base's 0.2.0 publishes.
        base = self.write("0.2.0", abi=b"abi 2\n")
        std.at = lambda ref: base if ref == "main" else None
        self.write("0.2.1", abi=b"abi 2\nchanged\n")
        with self.assertRaisesRegex(SystemExit, r"changes abi\.txt from 0\.2\.0's at main.*bump ABI"):
            std.check("main")
        self.write("0.3.0", abi=b"abi 3\n")
        self.assertEqual(std.check("main"), "new")

    def test_a_version_past_0_is_refused(self):
        self.write("1.0.0")
        with self.assertRaisesRegex(SystemExit, r"not 0\.<ABI>\.<patch>"):
            std.check()


if __name__ == "__main__":
    unittest.main()
