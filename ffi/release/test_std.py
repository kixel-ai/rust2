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

    def test_web_declarations_on_the_same_abi(self):
        read = "export declare function bytesRead(n: number): number;\n"
        path = std.CRATE / "web.d.ts"
        base = {**self.write("0.1.1"), path.name: read.encode()}
        self.write("0.1.2")
        for source in ("main", "crates.io"):
            std.at = lambda ref: base
            self.crates = {"0.1.1": crate("0.1.1", base)} if source == "crates.io" else {}
            for decl, compatible in [
                ("export {};\n", False),
                (read.replace("n: number", "n: string"), False),
                (read + "export declare const added: number;\n", True),
                (read.replace("n: number", "n: number, end?: number"), True),
            ]:
                with self.subTest(source=source, decl=decl):
                    path.write_text(decl, encoding="utf-8")
                    ref = "main" if source == "main" else None
                    if compatible:
                        self.assertEqual(std.check(ref), "new")
                    else:
                        with self.assertRaisesRegex(SystemExit, "bytesRead"):
                            std.check(ref)

    def test_web_consumers_use_the_replacement_class_and_brand(self):
        previous = (b"declare const brand: unique symbol;\n"
                    b"export type Offset = number & { readonly [brand]: true };\n"
                    b"export declare class Bytes { #private; private constructor(); at(index: number): number; }\n"
                    b"export declare function bytesRead(b: Bytes, offset: Offset): number;\n")
        before = {"abi.txt": b"abi", "web.d.ts": previous}
        after = {**before, "web.d.ts": previous.replace(b"offset: Offset)", b"offset: Offset, end?: number)")}
        std.check_line(after, before, "0.1.2", "0.1.1")
        after["web.d.ts"] = previous.replace(b"at(index: number)", b"at(index: 1)")
        with self.assertRaisesRegex(SystemExit, r"index|number"):
            std.check_line(after, before, "0.1.2", "0.1.1")

    def test_web_consumers_can_still_name_construct_and_mutate_types(self):
        previous = b"export type Place<T = number> = { v: T, label?: string };"
        before = {"abi.txt": b"abi", "web.d.ts": previous}
        for candidate in (previous.replace(b"v: T", b"readonly v: T"), previous.replace(b", label?: string", b""),
                          previous.replace(b" = number", b""), previous.replace(b"export type", b"type")):
            with self.subTest(candidate=candidate), self.assertRaisesRegex(SystemExit, "Place"):
                std.check_line({**before, "web.d.ts": candidate}, before, "0.1.2", "0.1.1")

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

    def test_version_is_canonical_with_u64_components(self):
        for version in ("1.0.0", "0.1", "0.1.0.0", "0.01.0", "0.1.00", "0.-1.0", "0.1.+1",
                        "0.1.0-pre", "0.1.0+build", "0.١.0", f"0.{2**64}.0", f"0.1.{2**64}"):
            with self.subTest(version=version):
                self.write(version)
                with self.assertRaisesRegex(SystemExit, r"not 0\.<ABI>\.<patch>"):
                    std.check()
        self.write(f"0.{2**64 - 1}.{2**64 - 1}")
        self.assertEqual(std.check(), "new")

    def test_version_must_not_regress_from_base(self):
        base = self.write("0.10.10")
        std.at = lambda ref: base
        for version in ("0.9.20", "0.10.2"):
            with self.subTest(version=version):
                self.write(version)
                with self.assertRaisesRegex(SystemExit, "older than 0.10.10 at main"):
                    std.check("main")

    def test_version_must_not_regress_from_newest_on_abi_line(self):
        for version in ("0.1.10", "0.1.2", "0.2.0"):
            self.crates[version] = crate(version, self.write(version))
        for version in ("0.1.2", "0.1.9"):
            with self.subTest(version=version):
                self.write(version)
                with self.assertRaisesRegex(SystemExit, "older than 0.1.10 on crates.io"):
                    std.check()
        self.write("0.1.11")
        self.assertEqual(std.check(), "new")


if __name__ == "__main__":
    unittest.main()
