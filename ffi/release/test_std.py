"""std.py's verdicts on the checkout's rust2-std against what crates.io holds, with crates.io stubbed."""

import gzip
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
import urllib.error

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

    def test_lockfile_and_build_output_are_not_contents(self):
        self.crates["0.1.0"] = crate("0.1.0", self.write("0.1.0"))
        (std.CRATE / "Cargo.lock").write_bytes(b"# resolved here\n")
        (std.CRATE / "target" / "debug").mkdir(parents=True)
        (std.CRATE / "target" / "debug" / "out").write_bytes(b"built\n")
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

    def test_version_is_canonical_with_u64_components(self):
        for version in ("1.0.0", "0.1", "0.1.0.0", "0.01.0", "0.1.00", "0.-1.0", "0.1.+1",
                        "0.1.0-pre", "0.1.0+build", "0.١.0", f"0.{2**64}.0", f"0.1.{2**64}"):
            with self.subTest(version=version):
                self.write(version)
                with self.assertRaisesRegex(SystemExit, r"not 0\.<ABI>\.<patch>"):
                    std.check()
        self.write(f"0.{2**64 - 1}.{2**64 - 1}")
        self.assertEqual(std.check(), "new")

    def test_skipped_patch_below_the_newest_is_new(self):
        for version in ("0.1.10", "0.2.0"):
            self.crates[version] = crate(version, self.write(version))
        for version in ("0.1.2", "0.1.9"):
            with self.subTest(version=version):
                self.write(version)
                self.assertEqual(std.check(), "new")
        self.write("0.1.11")
        self.assertEqual(std.check(), "new")

    def test_older_patch_crates_io_holds_is_published_with_its_contents(self):
        self.crates["0.1.2"] = crate("0.1.2", self.write("0.1.2"))
        self.crates["0.1.10"] = crate("0.1.10", self.write("0.1.10"))
        self.write("0.1.2")
        self.assertEqual(std.check(), "published")
        self.write("0.1.2", lib=b"// changed\n")
        with self.assertRaisesRegex(SystemExit, r"holds rust2-std 0\.1\.2 with other contents \(lib\.rs\)"):
            std.check()

    def test_skipped_patch_keeps_the_abi_of_its_line(self):
        self.crates["0.1.10"] = crate("0.1.10", self.write("0.1.10"))
        self.write("0.1.2", abi=b"abi 2\n")
        with self.assertRaisesRegex(SystemExit, r"changes abi\.txt from 0\.1\.10's"):
            std.check()

    def test_unreachable_registry_fails(self):
        self.crates["0.1.10"] = crate("0.1.10", self.write("0.1.10"))
        self.write("0.1.2")
        served = std.fetch
        self.addCleanup(setattr, std, "fetch", served)
        for host in ("https://index.crates.io/", "https://static.crates.io/"):
            def fetch(url, host=host):
                if url.startswith(host):
                    raise urllib.error.URLError("unreachable")
                return served(url)
            with self.subTest(host=host):
                std.fetch = fetch
                with self.assertRaises(urllib.error.URLError):
                    std.check()


if __name__ == "__main__":
    unittest.main()
