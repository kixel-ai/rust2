"""The builder's decisions that need no toolchain: names, versions, metadata, and manifests."""

import base64
import contextlib
import hashlib
import importlib.util
import io
import json
import os
import plistlib
import queue
import re
import shlex
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import textwrap
import tomllib
import unittest
import urllib.error
import xml.etree.ElementTree
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("package", HERE / "package.py")
package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package)
backend = package.backend


def info(root, **overrides):
    """Facts as `facts` reads them, for a package in `root`."""
    base = {
        "name": "moq-ffi", "version": "0.4.12", "description": "Media over QUIC,\n bindings",
        "license": "MIT OR Apache-2.0", "license_file": None, "repository": "https://github.com/moq-dev/moq",
        "homepage": None, "readme": None, "authors": [], "lib": "moq", "dir": str(root), "workspace": str(root),
        "examples": [],
        "epoch": 1_700_000_000, "sbom": b"{}\n", "std": "1.2.0",
    }
    return {**base, **overrides}


def export(root, floor="311"):
    """The parts of an export a wheel and a digest read, as bytes the exporter writes on every host."""
    (root / "python").mkdir(parents=True)
    (root / "swift").mkdir()
    (root / "include").mkdir()
    (root / "python/moq.py").write_bytes(b"PENDING = 0\n")
    (root / "include/moq.h").write_bytes(b"int moq_contract(void);\n")
    (root / "swift/moq.swift").write_bytes(b"import MoqFFI\n")
    (root / "Cargo.toml").write_bytes(f'[features]\npython = ["pyo3-ffi/abi3-py{floor}"]\n'
                                      'python-abi3t = ["pyo3-ffi/abi3t-py315"]\n'.encode())
    (root / "go/rt").mkdir(parents=True)
    (root / "go/go.mod").write_bytes(b"module moq.dev/moq-ffi\n\ngo 1.24\n")
    lines = ""
    for platform in package.GO_TARGETS.values():
        os_name, arch = platform.split("_")
        except_os = {"linux": ",!android", "darwin": ",!ios"}.get(os_name, "")
        lines += f"#cgo {os_name}{except_os},{arch} LDFLAGS: ${{SRCDIR}}/libmoq_{platform}.a -lgcc_s -lc\n"
    (root / "go/rt/rt.go").write_bytes(f"package rt\n\n/*\n{lines}*/\nimport \"C\"\n".encode())
    (root / "kotlin").mkdir()
    (root / "kotlin/moq.kt").write_bytes(b"package moq\n")
    (root / "kotlin/moq.pro").write_bytes(b"-keep class moq._Native { *; }\n")
    return root


def go_libs(root):
    """A directory of every Go target's library, as `build` names them."""
    (root / "libs").mkdir()
    for platform in package.GO_TARGETS.values():
        (root / "libs" / f"libmoq_{platform}.a").write_bytes(b"!<arch>\n")
    return root / "libs"


class Versions(unittest.TestCase):
    def test_release_and_prereleases(self):
        self.assertEqual(package.pep440("0.4.12"), "0.4.12")
        self.assertEqual(package.pep440("1.0.0-alpha.1"), "1.0.0a1")
        self.assertEqual(package.pep440("1.0.0-beta.0"), "1.0.0b0")
        self.assertEqual(package.pep440("2.1.0-rc.3"), "2.1.0rc3")

    def test_refuses_what_pypi_cannot_spell(self):
        for version in ("1.0.0-pre", "1.0.0+build.1", "1.0.0-alpha", "01.0.0", "1.0"):
            with self.assertRaises(SystemExit, msg=version):
                package.pep440(version)


    def test_facts_validates_the_release_tag_before_printing_outputs(self):
        for version, tag, accepted in [
            ("0.4.12", "moq-ffi-v0.4.12", True),
            ("0.4.12", "", True),
            ("0.4.12-rc.1", "moq-ffi-v0.4.12-rc.1", True),
            ("0.4.12-rc.1", "moq-ffi-v0.4.12", False),
            ("0.4.12", "another-v0.4.12", False),
        ]:
            with self.subTest(tag=tag, version=version), mock.patch.dict(os.environ), \
                    mock.patch.object(package, "facts", return_value=info("/src", version=version)), \
                    mock.patch.object(package.sys, "argv", ["package.py", "facts", "--manifest-path", "Cargo.toml",
                                                           f"--tag={tag}"]), \
                    mock.patch.object(package.sys, "stdout", io.StringIO()) as stdout:
                expected = f"moq-ffi-v{version}"
                if accepted:
                    package.main()
                    self.assertIn(f"tag={expected}\n", stdout.getvalue())
                else:
                    with self.assertRaises(SystemExit) as error:
                        package.main()
                    self.assertIn(tag, str(error.exception))
                    self.assertIn(expected, str(error.exception))
                    self.assertEqual(stdout.getvalue(), "")


class Baseline(unittest.TestCase):
    def test_breaking_is_the_leftmost_nonzero_part(self):
        for old, new, ok in [
            ("1.2.3", "1.9.0", True), ("1.2.3", "2.0.0", False),
            ("0.4.12", "0.4.13", True), ("0.4.12", "0.5.0", False),
            ("0.0.3", "0.0.4", False),
            ("1.0.0-rc.1", "1.0.0", False), ("1.0.0", "1.0.1-alpha.1", False),
        ]:
            self.assertEqual(package.compatible(old, new), ok, (old, new))

    def test_releases_a_version_answers_to(self):
        tags = ["moq-ffi-v0.4.10", "moq-ffi-v0.4.12", "moq-ffi-v0.5.0-rc.1", "other-v0.4.11", "moq-ffi-v0.4.11",
                "moq-ffi-v1.2.3", "moq-ffi-v1.3.0-rc.1"]
        self.assertEqual(package.earlier_releases("moq-ffi", "0.4.12", tags), ("0.4.11", "0.4.11"))
        self.assertEqual(package.earlier_releases("moq-ffi", "0.5.0", tags), ("0.5.0-rc.1", None))
        self.assertEqual(package.earlier_releases("moq-ffi", "0.4.10", tags), (None, None))
        # A prerelease between them leaves the stable release the baseline.
        self.assertEqual(package.earlier_releases("moq-ffi", "1.3.0", tags), ("1.3.0-rc.1", "1.2.3"))


def api(records, functions):
    """An api.json of these records and functions, each a dict of its own fields."""
    return {"api": {"records": records, "enums": [], "objects": [], "callbacks": [], "functions": functions,
                    "constants": [], "targets": ["x86_64-unknown-linux-gnu"]}}


def record(name, docs=""):
    return {"path": ["moq", name], "shown": ["moq", name], "on": 1, "docs": docs, "span": {"lo": len(docs)},
            "fields": [], "methods": []}


def function(name, ret):
    return {"path": ["moq", name], "shown": ["moq", name], "on": 1, "docs": "", "params": [], "ok": ret}


class Changes(unittest.TestCase):
    def test_binding_renames_only_compare_shared_keys(self):
        old = api([], [function("open", None), function("close", None)])
        new = api([], [function("open", None), function("seek", None)])
        old["names"] = {"Python": {"fn moq::open": "open", "fn moq::close": "close"},
                        "Go": {"fn moq::open": "Open", "fn moq::close": "Close"}, "C": {"prefix": "moq"}}
        new["names"] = {"Python": {"fn moq::open": "open_track", "fn moq::seek": "seek"},
                        "Go": {"fn moq::open": "Open", "fn moq::seek": "Seek"}, "C": {"prefix": "moq2"}}
        self.assertEqual(package.changes(old, new, "0.4.11"), "## API changes since 0.4.11\n"
                         "\n### Removed\n\n- fn `moq::close`\n"
                         "\n### Renamed\n\n- Python fn `moq::open` from `open` to `open_track`\n"
                         "\n### Added\n\n- fn `moq::seek`\n")
        del old["names"]
        self.assertNotIn("### Renamed", package.changes(old, new, "0.4.11"))

    def test_exception_and_overload_names(self):
        old = api([], [function("open", None)])
        new = api([], [function("open", None)])
        old["names"] = {
            "Kotlin": {"error vec_u16": "ListError", "error vec_u16 / as List<UShort>": "ListError",
                       "error vec_u16 / as UShortArray": "ArrayError"},
            "Swift": {"fn moq::open / omitted ": "open", "fn moq::open / omitted 0,2": "open"},
        }
        new["names"] = {
            "Kotlin": {"error vec_u16": "WordArrayError", "error vec_u16 / as List<UShort>": "ListError",
                       "error vec_u16 / as UShortArray": "WordArrayError"},
            "Swift": {"fn moq::open / omitted ": "openTrack", "fn moq::open / omitted 0,2": "`open`"},
        }
        self.assertEqual(package.changes(old, new, "0.4.11"), "## API changes since 0.4.11\n"
                         "\n### Renamed\n\n"
                         "- Kotlin exception class for `vec_u16` / as `UShortArray` from `ArrayError` to `WordArrayError`\n"
                         "- Swift fn `moq::open` / overload omitting Rust parameter indices 0,2 (zero-based)"
                         " from `open` to `` `open` ``\n"
                         "- Swift fn `moq::open` / overload with all Rust parameters from `open` to `openTrack`\n")

    def test_exception_aliases_do_not_repeat_a_rename(self):
        old = api([], [])
        new = api([], [])
        old["names"] = {"Kotlin": {"error vec_u16": "ArrayError", "error vec_u16 / as UShortArray": "ArrayError"}}
        new["names"] = {"Kotlin": {"error vec_u16": "WordArrayError", "error vec_u16 / as UShortArray": "WordArrayError"}}
        text = package.changes(old, new, "0.4.11")
        self.assertEqual(text.count("from `ArrayError` to `WordArrayError`"), 1)
        self.assertIn("/ as `UShortArray`", text)
        # A native type can be respelled even as its exception class changes.
        new["names"]["Kotlin"]["error vec_u16 / as List<UShort>"] = new["names"]["Kotlin"].pop(
            "error vec_u16 / as UShortArray")
        rename = "exception class for `vec_u16` from `ArrayError` to `WordArrayError`"
        self.assertIn(rename, package.changes(old, new, "0.4.11"))
        del old["names"]["Kotlin"]["error vec_u16 / as UShortArray"]
        self.assertIn(rename, package.changes(old, new, "0.4.11"))

    def test_member_names_render_as_code(self):
        old = api([], [])
        new = api([], [])
        key = "type moq::State / variant Open / field _track_"
        old["names"] = {"Python": {key: "_track_"}}
        new["names"] = {"Python": {key: "track"}}
        self.assertIn("Python type `moq::State` / variant `Open` / field `_track_` from `_track_` to `track`",
                      package.changes(old, new, "0.4.11"))

    def test_proof_metadata_is_not_an_api_change(self):
        def snapshot(proven):
            accessor = {"Field": {"set": False, "through": True}}
            if proven:
                accessor["Field"].update(read="Copy", unfrozen=True, copy=True)
            getter = {**function("seq", "U64"), "path": ["moq", "Track", "seq"], "shown": ["moq", "Track", "seq"],
                      "access": accessor}
            open_track = function("open", {"Record": 0})
            if proven:
                getter["leaf"] = open_track["leaf"] = True
            track = {**record("Track"), "methods": [getter], "traits": {"eq": True, "hash": True},
                     "opaque": {"size": 16, "align": 8, "dense": proven, "lifetimes": 0, "foreign": False}}
            if proven:
                track["traits"].update(leaf_eq=True, leaf_hash=True, leaf_sized=True)
                track["sizes"] = {"x86_64-unknown-linux-gnu": 16}
            return api([track], [open_track])

        old, new = snapshot(False), snapshot(True)
        self.assertEqual(package.changes(old, new, "0.4.11"), "## API changes since 0.4.11\n\nNone.\n")
        # The opaque layout and the field access are still public.
        new["api"]["records"][0]["opaque"]["size"] = 24
        new["api"]["records"][0]["methods"][0]["access"]["Field"].pop("through")
        self.assertEqual(package.changes(old, new, "0.4.11"), "## API changes since 0.4.11\n"
                         "\n### Changed\n\n- get `moq::Track::seq`\n- struct `moq::Track`\n")

    def test_types_are_named_not_indexed(self):
        # A record added before `Track` moves its index, which changes nothing that names it.
        old = api([record("Track")], [function("open", {"Record": 0}), function("close", None)])
        new = api([record("Group", docs="new docs"), record("Track", docs="moved")],
                  [function("open", {"Record": 1}), function("seek", {"Record": 0})])
        text = package.changes(old, new, "0.4.11")
        self.assertEqual(text, "## API changes since 0.4.11\n\n### Removed\n\n- fn `moq::close`\n"
                               "\n### Added\n\n- fn `moq::seek`\n- struct `moq::Group`\n")
        # An object added before the one a function's task makes moves its index too.
        def obj(name):
            return {**record(name), "fields": None}
        def poll(i):
            return {**function("poll", None), "task": {"at": 0, "kind": {"Made": {"object": i, "make": "new"}}}}
        old = api([], [poll(0)])
        old["api"]["objects"] = [obj("Waiter")]
        new = api([], [poll(1)])
        new["api"]["objects"] = [obj("Clock"), obj("Waiter")]
        self.assertEqual(package.changes(old, new, "0.4.11"), "## API changes since 0.4.11\n\n### Added\n\n- type `moq::Clock`\n")

    def test_accessors_and_nested_targets(self):
        def method(name, access):
            return {**function(name, None), "access": access}
        old = api([{**record("Track"), "methods": [method("seq", {"Field": {"shared": False, "set": False}}),
                                                     method("seq", {"Field": {"shared": False, "set": True}})],
                    "variants": [{"name": "A", "on": 1}]}], [])
        # A target sorting first shifts every mask, whose targets stay the same.
        new = api([{**record("Track"), "on": 2,
                    "methods": [{**method("seq", {"Field": {"shared": False, "set": False}}), "on": 2}],
                    "variants": [{"name": "A", "on": 2}]}], [])
        new["api"]["targets"] = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]
        text = package.changes(old, new, "0.4.11")
        self.assertIn("### Removed\n\n- set `moq::seq`\n", text)
        self.assertNotIn("struct `moq::Track`", text)

    def test_a_signature_change(self):
        old = api([record("Track"), record("Group")], [function("open", {"Record": 0})])
        new = api([record("Track"), record("Group")], [function("open", {"Record": 1})])
        self.assertIn("### Changed\n\n- fn `moq::open`\n", package.changes(old, new, "0.4.11"))


class Names(unittest.TestCase):
    def test_swift_module_matches_the_exporter(self):
        self.assertEqual(package.pascal("moq"), "Moq")
        self.assertEqual(package.pascal("moq_ffi"), "MoqFfi")
        self.assertEqual(package.pascal("api"), "Api")

    def test_library_of_any_crate_type(self):
        for kinds in (["lib"], ["rlib"], ["dylib"], ["cdylib", "rlib"], ["staticlib"]):
            targets = [{"kind": kinds, "name": "dep-fixture"}, {"kind": ["example"], "name": "transcript"}]
            self.assertEqual(package.library({"name": "dep-fixture", "targets": targets}), "dep_fixture", kinds)
        for targets in ([{"kind": ["proc-macro"], "name": "derive"}], [{"kind": ["bin"], "name": "tool"}]):
            with self.assertRaises(SystemExit):
                package.library({"name": "tool", "targets": targets})

    def test_wheel_platforms(self):
        self.assertEqual(package.wheel_platform("aarch64-apple-darwin"), "macosx_11_0_arm64")
        self.assertEqual(package.wheel_platform("x86_64-pc-windows-msvc"), "win_amd64")
        with self.assertRaises(SystemExit):
            package.wheel_platform("armv7-unknown-linux-gnueabihf")
        self.assertEqual(package.library_name("moq", "x86_64-pc-windows-msvc"), "moq.dll")
        self.assertEqual(package.library_name("moq", "aarch64-apple-darwin"), "libmoq.dylib")
        self.assertEqual(package.library_name("moq", "aarch64-unknown-linux-gnu"), "libmoq.so")


class Wheel(unittest.TestCase):
    def test_metadata_and_record(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "LICENSE-MIT").write_text("MIT\n")
            (root / "LICENSE-APACHE").write_text("Apache\n")
            built = export(root / "export")
            library = root / "libmoq.so"
            library.write_bytes(b"\x7fELF")
            out = root / "out"
            out.mkdir()
            wheel = package.write_wheel(info(root), built, library, "x86_64-unknown-linux-gnu", out, "abi3")
            self.assertEqual(wheel.name, "moq_ffi-0.4.12-cp311-abi3-linux_x86_64.whl")
            package.check_wheel(wheel)
            with zipfile.ZipFile(wheel) as archive:
                names = set(archive.namelist())
                meta = archive.read("moq_ffi-0.4.12.dist-info/METADATA").decode()
            self.assertIn("moq/__init__.py", names)
            self.assertIn("moq/py.typed", names)
            self.assertIn("moq/libmoq.so", names)
            self.assertIn("moq_ffi-0.4.12.dist-info/licenses/LICENSE-MIT", names)
            self.assertIn("Requires-Python: >=3.11\n", meta)
            low, high = package.std_requirement(package.std_version("python"))
            self.assertIn(f"Requires-Dist: rust2-std>={low},<{high}\n", meta)
            self.assertIn("Summary: Media over QUIC, bindings\n", meta)
            self.assertIn("License-Expression: MIT OR Apache-2.0\n", meta)
            self.assertIn("Project-URL: Repository, https://github.com/moq-dev/moq\n", meta)

    def test_a_free_threaded_wheel_has_the_same_metadata(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            library = root / "libmoq.so"
            library.write_bytes(b"\x7fELF")
            wheel = package.write_wheel(info(root), export(root / "export"), library, "x86_64-unknown-linux-gnu",
                                        root, "abi3t")
            self.assertEqual(wheel.name, "moq_ffi-0.4.12-cp315-abi3t-linux_x86_64.whl")
            with zipfile.ZipFile(wheel) as archive:
                self.assertIn("Requires-Python: >=3.11\n", archive.read("moq_ffi-0.4.12.dist-info/METADATA").decode())
                self.assertIn("Tag: cp315-abi3t-linux_x86_64\n",
                              archive.read("moq_ffi-0.4.12.dist-info/WHEEL").decode())

    def test_refuses_a_legacy_license(self):
        with self.assertRaises(SystemExit):
            package.metadata(info("/src", license="MIT/Apache-2.0"), 11)

    def test_directory_entries_are_not_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            library = root / "libmoq.dylib"
            library.write_bytes(b"\xcf\xfa\xed\xfe")
            wheel = package.write_wheel(info(root), export(root / "export"), library, "aarch64-apple-darwin", root, "abi3")
            repaired = root / "repaired.whl"
            # As delocate and auditwheel rewrite a wheel: each directory listed before its files.
            with zipfile.ZipFile(wheel) as src, zipfile.ZipFile(repaired, "w") as dst:
                dst.writestr("moq/", b"")
                dst.writestr("moq_ffi-0.4.12.dist-info/", b"")
                for name in src.namelist():
                    dst.writestr(name, src.read(name))
            package.check_wheel(repaired)

    def test_vendored_libraries_are_each_tools(self):
        with tempfile.TemporaryDirectory() as tmp:
            wheel = Path(tmp) / "repaired.whl"
            # Where auditwheel and delvewheel, then delocate, put the libraries they copy in.
            with zipfile.ZipFile(wheel, "w") as archive:
                for name in ("moq/libmoq.so", "moq_ffi.libs/", "moq_ffi.libs/libssl-1a2b.so.3",
                             "moq/.dylibs/libz.1.dylib", "moq_ffi-0.4.12.dist-info/RECORD"):
                    archive.writestr(name, b"")
            self.assertEqual(package.vendored(wheel), ["libssl-1a2b.so.3", "libz.1.dylib"])

    def test_a_tampered_record_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            library = root / "moq.dll"
            library.write_bytes(b"MZ")
            wheel = package.write_wheel(info(root), export(root / "export"), library, "x86_64-pc-windows-msvc", root, "abi3")
            tampered = root / "tampered.whl"
            with zipfile.ZipFile(wheel) as src, zipfile.ZipFile(tampered, "w") as dst:
                for name in src.namelist():
                    data = src.read(name)
                    dst.writestr(name, b"MZ!" if name.endswith("moq.dll") else data)
            with self.assertRaises(SystemExit):
                package.check_wheel(tampered)

    def test_floor_comes_from_the_glue(self):
        with tempfile.TemporaryDirectory() as tmp:
            built = export(Path(tmp), "312")
            self.assertEqual(package.python_floor(built), 12)
            self.assertEqual(package.python_floor(built, "abi3t"), 15)


class Reproducible(unittest.TestCase):
    def wheel(self, root, **touch):
        """A wheel built from inputs of the given mtimes, whose repair tool put its files in any order and time."""
        built = export(root / "export")
        library = root / "libmoq.so"
        library.write_bytes(b"\x7fELF")
        for path in (library, built / "python/moq.py"):
            os.utime(path, (touch.get("time", 0), touch.get("time", 0)))
        return package.write_wheel(info(root), built, library, "x86_64-unknown-linux-gnu", root, "abi3")

    def test_wheel_bytes_ignore_when_and_where(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            first = self.wheel(Path(a), time=1_000_000_000)
            second = self.wheel(Path(b), time=1_600_000_000)
            self.assertEqual(first.read_bytes(), second.read_bytes())
            with zipfile.ZipFile(first) as archive:
                names = archive.namelist()
                self.assertTrue(all(entry.date_time == (2023, 11, 14, 22, 13, 20) for entry in archive.infolist()))
            self.assertTrue(names[-1].endswith(".dist-info/RECORD"))
            self.assertEqual(names[:2], ["moq/__init__.py", "moq/libmoq.so"])

    def test_a_repair_tools_wheel_is_rewritten_as_one_of_ours(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            wheel = self.wheel(root)
            repaired = root / "repaired.whl"
            with zipfile.ZipFile(wheel) as src, zipfile.ZipFile(repaired, "w") as dst:
                # As a repair tool leaves it: directories, reversed order, its own times, and a RECORD of its own.
                dst.writestr("moq/", b"")
                for name in reversed(src.namelist()):
                    entry = zipfile.ZipInfo(name, (2031, 5, 6, 7, 8, 10))
                    entry.external_attr = src.getinfo(name).external_attr
                    dst.writestr(entry, b"other\n" if name.endswith("/RECORD") else src.read(name))
            package.normalize_wheel(repaired, 1_700_000_000)
            package.check_wheel(repaired)
            self.assertEqual(repaired.read_bytes(), wheel.read_bytes())

    def test_the_sbom_rides_in_the_wheel(self):
        with tempfile.TemporaryDirectory() as tmp:
            with zipfile.ZipFile(self.wheel(Path(tmp))) as archive:
                self.assertEqual(archive.read("moq_ffi-0.4.12.dist-info/sboms/moq-ffi.cdx.json"), b"{}\n")

    def test_xcframework_zip_ignores_mtimes_and_umask(self):
        with tempfile.TemporaryDirectory() as tmp:
            zips = []
            for index, (mode, time) in enumerate(((0o644, 1), (0o664, 2_000_000_000))):
                tree = Path(tmp) / str(index) / "MoqFFI.xcframework"
                (tree / "macos").mkdir(parents=True)
                (tree / "Info.plist").write_text("plist\n")
                (tree / "macos/libmoq.a").write_bytes(b"!<arch>\n")
                for path in (tree, tree / "macos", tree / "Info.plist", tree / "macos/libmoq.a"):
                    os.utime(path, (time, time))
                (tree / "Info.plist").chmod(mode)
                package.zip_tree(tree, Path(tmp) / f"{index}.zip", 1_700_000_000)
                zips.append((Path(tmp) / f"{index}.zip").read_bytes())
            self.assertEqual(zips[0], zips[1])
            with zipfile.ZipFile(Path(tmp) / "0.zip") as archive:
                self.assertEqual(archive.namelist(), [
                    "MoqFFI.xcframework/", "MoqFFI.xcframework/Info.plist", "MoqFFI.xcframework/macos/",
                    "MoqFFI.xcframework/macos/libmoq.a"])

    def test_xcframework_plist_lists_libraries_in_name_order(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "Info.plist"
            libraries = [{"LibraryIdentifier": name} for name in ("macos-arm64", "ios-arm64-simulator", "ios-arm64")]
            for order in (libraries, libraries[::-1]):
                path.write_bytes(package.plistlib.dumps({"AvailableLibraries": order, "CFBundlePackageType": "XFWK"}))
                package.sort_plist(path)
                first = path.read_bytes() if order is libraries else first
            self.assertEqual(path.read_bytes(), first)
            self.assertEqual([x["LibraryIdentifier"] for x in package.plistlib.loads(first)["AvailableLibraries"]],
                             ["ios-arm64", "ios-arm64-simulator", "macos-arm64"])

    def test_a_symlink_in_the_xcframework_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree = Path(tmp) / "MoqFFI.xcframework"
            tree.mkdir()
            (tree / "link").symlink_to("target")
            with self.assertRaises(SystemExit):
                package.zip_tree(tree, Path(tmp) / "out.zip", 1_700_000_000)

    def test_epoch_is_the_environment_or_the_commit(self):
        with mock.patch.dict(os.environ, {"SOURCE_DATE_EPOCH": "1700000000"}):
            self.assertEqual(package.epoch("."), 1_700_000_000)
        with mock.patch.dict(os.environ, {"SOURCE_DATE_EPOCH": "86400"}), self.assertRaises(SystemExit):
            package.epoch(".")
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ):
            os.environ.pop("SOURCE_DATE_EPOCH", None)
            git = ["git", "-C", tmp, "-c", "user.name=t", "-c", "user.email=t@t"]
            subprocess.run([*git, "init", "-q"], check=True)
            subprocess.run([*git, "commit", "-q", "--allow-empty", "-m", "x", "--date", "2023-11-14T22:13:20Z"],
                           check=True, env={**os.environ, "GIT_COMMITTER_DATE": "2023-11-14T22:13:20Z"})
            self.assertEqual(package.epoch(tmp), 1_700_000_000)

    def test_paths_are_remapped_and_rustflags_kept(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"RUSTFLAGS": "-C target-cpu=native -Lnative=C:\\deps", "CARGO_HOME": "/home/u/.cargo"}):
            os.environ.pop("CARGO_ENCODED_RUSTFLAGS", None)
            env = package.reproducible(info(tmp), Path(tmp) / "export", "x86_64-unknown-linux-gnu")
            flags = env["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            # Cargo splits on whitespace alone, so a Windows path keeps its backslash.
            self.assertEqual(flags[:3], ["-C", "target-cpu=native", "-Lnative=C:\\deps"])
            # rustc and cc see the host's own spelling of each directory.
            nested = Path(tmp) / "export"
            self.assertIn(f"--remap-path-prefix={nested}=/export", flags)
            # The deeper directory comes last, as rustc prefers the last match.
            self.assertLess(flags.index(f"--remap-path-prefix={tmp}=/source"), flags.index(f"--remap-path-prefix={nested}=/export"))
            self.assertEqual(env["SOURCE_DATE_EPOCH"], "1700000000")
            self.assertIn(f"-ffile-prefix-map={tmp}=/source", env["CFLAGS"])
            self.assertIn(f"-ffile-prefix-map={tmp}=/source", env["CXXFLAGS"])
            windows = package.reproducible(info(tmp), Path(tmp) / "export", "x86_64-pc-windows-msvc")
            self.assertIn("link-arg=/Brepro", windows["CARGO_ENCODED_RUSTFLAGS"])
            self.assertNotIn("CFLAGS", windows)
            self.assertNotIn("CXXFLAGS", windows)
            apple = package.reproducible(info(tmp), Path(tmp), "aarch64-apple-darwin")
            self.assertEqual(apple["ZERO_AR_DATE"], "1")
            # The install name is the generated crate's alone, so every Apple build shares its dependencies' flags.
            self.assertNotIn("install_name", apple["CARGO_ENCODED_RUSTFLAGS"])
            self.assertEqual(apple["RUST2_FFI_INSTALL_NAME"], "@rpath/libmoq.dylib")
            named = package.reproducible(info(tmp), Path(tmp), "aarch64-apple-darwin", "libmoq.0.4.12.dylib")
            self.assertEqual(named["RUST2_FFI_INSTALL_NAME"], "@rpath/libmoq.0.4.12.dylib")
            self.assertNotIn("RUST2_FFI_INSTALL_NAME", windows)
            # The rust2-std the export patches in, outside the workspace, is spelled alike wherever it is.
            nested.mkdir()
            (nested / "Cargo.toml").write_text('[patch.crates-io]\nrust2-std = { path = "../../std" }\n')
            flags = package.reproducible(info(tmp), nested, "x86_64-unknown-linux-gnu")["CARGO_ENCODED_RUSTFLAGS"]
            self.assertIn(f"--remap-path-prefix={Path(tmp).parent / 'std'}=/rust2-std", flags.split("\x1f"))

    def test_licenses_fall_back_to_the_repository_root(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / ".git").mkdir()
            (root / "LICENSE-MIT").write_text("MIT\n")
            crate = root / "fixtures" / "api"
            crate.mkdir(parents=True)
            self.assertEqual(package.licenses(info(crate, workspace=str(root / "fixtures"))), [root / "LICENSE-MIT"])
            (crate / "LICENSE-APACHE").write_text("Apache\n")
            self.assertEqual(package.licenses(info(crate, workspace=str(root / "fixtures"))), [crate / "LICENSE-APACHE"])

    def test_an_empty_encoded_rustflags_is_no_flags(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_ENCODED_RUSTFLAGS": "", "RUSTFLAGS": "-C x", "CARGO_HOME": tmp + "/home"}):
            env = package.reproducible(info(tmp), Path(tmp) / "export", "x86_64-unknown-linux-gnu")
            flags = env["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            self.assertTrue(flags[0].startswith("--remap-path-prefix="), flags)
            self.assertNotIn("-C", flags)

    def test_both_spellings_of_a_linked_directory_are_remapped(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": tmp + "/home"}):
            os.environ.pop("CARGO_ENCODED_RUSTFLAGS", None)
            real = Path(tmp).resolve() / "real"
            (real / "export").mkdir(parents=True)
            (Path(tmp) / "link").symlink_to(real, target_is_directory=True)
            link = Path(tmp) / "link"
            flags = package.reproducible(info(link), link / "export", "x86_64-unknown-linux-gnu")["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
            for spelled in (link, real):
                self.assertIn(f"--remap-path-prefix={spelled}=/source", flags)
                self.assertIn(f"--remap-path-prefix={spelled / 'export'}=/export", flags)

    def test_a_build_reaches_its_packages_through_the_link(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": tmp + "/home"}):
            root = Path(tmp).resolve()
            crate, export = root / "checkout/source/crate", root / "checkout/export"
            crate.mkdir(parents=True)
            export.mkdir()
            (export / "Cargo.toml").write_text('[dependencies]\ncrate = { path = "../source/crate" }\n')
            (crate / "Cargo.toml").write_text('[package]\nname = "crate"\n')
            (root / "checkout/source/Cargo.toml").write_text('[workspace]\nmembers = ["crate"]\n')
            link = root / "link"
            graph = ([crate], [root / "checkout/source/Cargo.toml"])
            # Where cargo runs, and so where it reads its config from.
            manifest = export / "Cargo.toml"
            with mock.patch.object(package, "LINK", link), mock.patch.object(package, "local_packages", return_value=graph):
                with package.linked(manifest, export) as spell:
                    # The deepest directory holding the export, the crate, and its workspace root.
                    self.assertEqual(link.resolve(), root / "checkout")
                    self.assertEqual(spell(export), link / "export")
                    self.assertEqual(spell(crate), link / "source/crate")
                    # A second build while one holds the link would build the other's sources.
                    with self.assertRaises(SystemExit), package.linked(manifest, export):
                        pass
                self.assertFalse(os.path.lexists(link))
                self.assertTrue(export.is_dir())
                # A package named by its absolute path would be two packages, by it and through the link.
                (crate / "Cargo.toml").write_text(f'[package]\nname = "crate"\n\n[dependencies]\nother = {{ path = {json.dumps(str(root))} }}\n')
                with package.linked(manifest, export) as spell:
                    self.assertFalse(os.path.lexists(link))
                    self.assertEqual(spell(export), export)
                # So would one a cargo config names, which cargo joins from the config's real directory.
                (crate / "Cargo.toml").write_text('[package]\nname = "crate"\n')
                (root / "checkout/.cargo").mkdir()
                for config in ('[patch.crates-io]\nother = { path = "source/other" }\n', 'paths = ["source/other"]\n'):
                    (root / "checkout/.cargo/config.toml").write_text(config)
                    with package.linked(manifest, export) as spell:
                        self.assertFalse(os.path.lexists(link))
                        self.assertEqual(spell(export), export)
                (root / "checkout/.cargo/config.toml").write_text('[build]\nincremental = false\n')
                with package.linked(manifest, export) as spell:
                    self.assertEqual(spell(export), link / "export")

    def test_a_relative_cargo_home_is_where_cargo_runs(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": "home"}):
            crate = Path(tmp).resolve() / "crate"
            (crate / "home").mkdir(parents=True)
            (crate / "home/config.toml").write_text('paths = ["other"]\n')
            self.assertIn(crate / "home/config.toml", [found for found, _ in package.cargo_configs(crate)])

    def test_a_path_cc_would_split_fails(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": tmp + "/home"}):
            os.environ.pop("CARGO_ENCODED_RUSTFLAGS", None)
            spaced = Path(tmp) / "a b"
            with self.assertRaises(SystemExit):
                package.reproducible(info(tmp), spaced, "x86_64-unknown-linux-gnu")
            # MSVC's C flags are not CFLAGS, so a space there is harmless.
            package.reproducible(info(tmp), spaced, "x86_64-pc-windows-msvc")

    def test_a_cargo_config_that_RUSTFLAGS_would_replace_fails(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": tmp + "/home"}):
            crate = Path(tmp) / "crate"
            (crate / ".cargo").mkdir(parents=True)
            (crate / ".cargo/config.toml").write_text('[target.x86_64-pc-windows-msvc]\nrustflags = ["-C", "x"]\n')
            self.assertEqual(list(package.rustflags_config(crate, "x86_64-unknown-linux-gnu")), [])
            self.assertEqual(len(list(package.rustflags_config(crate, "x86_64-pc-windows-msvc"))), 1)
            (crate / ".cargo/config.toml").write_text('[build]\nrustflags = ["-C", "x"]\n')
            with self.assertRaises(SystemExit):
                package.reproducible(info(crate), crate / "export", "x86_64-unknown-linux-gnu")

    def test_same_names_what_differs(self):
        with tempfile.TemporaryDirectory() as tmp:
            roots = [Path(tmp) / "a", Path(tmp) / "b"]
            for root in roots:
                (root / "static/aarch64-apple-ios").mkdir(parents=True)
                (root / "static/aarch64-apple-ios/libmoq.a").write_bytes(b"!<arch>\n")
                (root / "wheels").mkdir()
            first = self.wheel(roots[0])
            second = self.wheel(roots[1])
            for root, wheel in zip(roots, (first, second)):
                wheel.replace(root / "wheels" / wheel.name)
            package.same(roots[0], roots[1])
            (roots[1] / "static/aarch64-apple-ios/libmoq.a").write_bytes(b"!<arch>\nother\n")
            with self.assertRaisesRegex(SystemExit, "static/aarch64-apple-ios/libmoq.a"):
                package.same(roots[0], roots[1])


class Sbom(unittest.TestCase):
    def crate(self, root):
        """A generated crate whose normal, proc-macro, and build dependencies are each a path crate."""
        for name, extra in (("dep", ""), ("builder", ""), ("derive", "[lib]\nproc-macro = true\n")):
            (root / name / "src").mkdir(parents=True)
            (root / name / "src/lib.rs").write_text("")
            (root / name / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "1.2.3"\nedition = "2021"\nlicense = "MIT/Apache-2.0"\n{extra}')
        (root / "glue/src").mkdir(parents=True)
        (root / "glue/src/lib.rs").write_text("")
        (root / "glue/Cargo.toml").write_text(
            '[package]\nname = "glue"\nversion = "0.0.0"\nedition = "2021"\n[features]\npython = []\n'
            '[dependencies]\ndep = { path = "../dep" }\nderive = { path = "../derive" }\n'
            '[build-dependencies]\nbuilder = { path = "../builder" }\n[workspace]\n')
        subprocess.run(["cargo", "generate-lockfile", "--offline", "--manifest-path", root / "glue/Cargo.toml"], check=True,
                       capture_output=True)
        return root / "glue/Cargo.toml"

    def test_what_ships_is_what_the_library_links(self):
        with tempfile.TemporaryDirectory() as tmp:
            crate = self.crate(Path(tmp))
            first = package.sbom(info(tmp, name="moq-ffi", version="0.4.12"), crate)
            self.assertEqual(first, package.sbom(info(tmp, name="moq-ffi", version="0.4.12"), crate))
            document = json.loads(first)
            self.assertEqual(document["bomFormat"], "CycloneDX")
            # actions/attest rejects a CycloneDX file without one.
            self.assertRegex(document["serialNumber"], r"urn:uuid:[0-9a-f-]{36}")
            self.assertEqual(document["metadata"]["timestamp"], "2023-11-14T22:13:20Z")
            self.assertEqual([c["name"] for c in document["components"]], ["dep"])
            self.assertEqual(document["components"][0]["licenses"], [{"license": {"name": "MIT/Apache-2.0"}}])
            self.assertEqual(document["dependencies"], [
                {"ref": "pkg:cargo/dep@1.2.3", "dependsOn": []},
                {"ref": "pkg:cargo/moq-ffi@0.4.12", "dependsOn": ["pkg:cargo/dep@1.2.3"]},
            ])


    def test_one_version_from_two_sources_is_two_components(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            crate = self.crate(root)
            # The same name and version again, from a git repository.
            fork = root / "fork"
            shutil.copytree(root / "dep", fork)
            git = ["git", "-C", str(fork), "-c", "user.name=t", "-c", "user.email=t@t"]
            subprocess.run([*git, "init", "-q"], check=True)
            subprocess.run([*git, "add", "."], check=True)
            subprocess.run([*git, "commit", "-q", "-m", "x"], check=True)
            manifest = crate.read_text().replace("[build-dependencies]", f'forked = {{ package = "dep", git = "{fork.as_uri()}" }}\n[build-dependencies]')
            crate.write_text(manifest)
            # A local repository, which cargo fetches without a network.
            subprocess.run(["cargo", "generate-lockfile", "--manifest-path", crate], check=True, capture_output=True)
            document = json.loads(package.sbom(info(tmp, name="moq-ffi", version="0.4.12"), crate))
            refs = [c["bom-ref"] for c in document["components"]]
            self.assertEqual(len(refs), 2)
            self.assertIn("pkg:cargo/dep@1.2.3", refs)
            self.assertTrue(any(ref.startswith("pkg:cargo/dep@1.2.3?vcs_url=git%2Bfile") for ref in refs), refs)


class Archive(unittest.TestCase):
    def test_members_that_differ_are_named(self):
        def ar(*members):
            out = b"!<arch>\n"
            for name, date, body in members:
                out += f"{name + '/':<16}{date:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n".encode() + body + b"\n" * (len(body) % 2)
            return out
        with tempfile.TemporaryDirectory() as tmp:
            one, two = Path(tmp) / "one.a", Path(tmp) / "two.a"
            one.write_bytes(ar(("a.o", 0, b"same"), ("b.o", 0, b"before")))
            two.write_bytes(ar(("a.o", 0, b"same"), ("b.o", 5, b"before")))
            lines = package.ar_diff(one, two)
            self.assertEqual(len(lines), 1)
            self.assertIn("b.o", lines[0])


class ImportNames(unittest.TestCase):
    @staticmethod
    def archive(*members):
        out = b"!<arch>\n"
        for name, body in members:
            out += f"{name + '/':<16}{0:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n".encode() + body + b"\n" * (len(body) % 2)
        return out

    def test_only_the_import_library_loses_its_random_directory(self):
        imported = b"_head_D__a_x_out_rustc4TX99l_kernel32_dll_imports_lib\x00"
        data = b"_out_rustcAbCdEf_kernel32_dll_imports_lib is a string the crate returns"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "lib.a"
            path.write_bytes(self.archive(("", imported), ("kernel32.dllh.o", imported), ("api.o", data)))
            package.fix_import_names(path)
            members = package.ar_members(path)
            self.assertEqual(members["kernel32.dllh.o"][0], imported.replace(b"4TX99l", b"000000"))
            self.assertEqual(members["api.o"][0], data)

    def test_any_imported_files_lose_it_too(self):
        exe = b"_head_D__a_x_out_rustcffeyij_ntoskrnl_exe_imports_lib\x00"
        drv = b"_head_D__a_x_out_rustcwN6OqG_winspool_drv_imports_lib\x00"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "lib.a"
            path.write_bytes(self.archive(("", exe + drv), ("nt.exes12.o", exe), ("ws.drvh.o", drv)))
            package.fix_import_names(path)
            members = package.ar_members(path)
            self.assertEqual(members["nt.exes12.o"][0], exe.replace(b"ffeyij", b"000000"))
            self.assertEqual(members["ws.drvh.o"][0], drv.replace(b"wN6OqG", b"000000"))


class BsdArchive(unittest.TestCase):
    def test_extended_names_are_read_from_the_data(self):
        body = b"a_long_object_name.o\0\0\0\0" + b"CONTENT"
        header = f"{'#1/24':<16}{0:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n".encode()
        data = b"!<arch>\n" + header + body + b"\n" * (len(body) % 2)
        entries = package.ar_entries(data)
        self.assertEqual([(name, data[start:end]) for name, _, start, end in entries], [("a_long_object_name.o", b"CONTENT")])


class Purl(unittest.TestCase):
    def test_each_registry_is_its_own_package(self):
        def purl(source):
            return package.purl({"name": "dep", "version": "1.2.3", "source": source})
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        self.assertEqual(purl(crates_io), "pkg:cargo/dep@1.2.3")
        self.assertEqual(purl(None), "pkg:cargo/dep@1.2.3")
        git = purl("registry+https://example.com/index")
        sparse = purl("sparse+https://example.com/index/")
        self.assertIn("?repository_url=https%3A%2F%2Fexample.com%2Findex", git)
        self.assertIn("?repository_url=https%3A%2F%2Fexample.com%2Findex%2F", sparse)
        self.assertEqual(len({purl(crates_io), git, sparse}), 3)


class Digest(unittest.TestCase):
    def test_any_byte_splits_the_hosts(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            first, second = export(Path(a)), export(Path(b))
            self.assertEqual(package.digest(first, "moq"), package.digest(second, "moq"))
            # A Windows checkout once turned the embedded runtime CRLF.
            (second / "python/moq.py").write_bytes(b"PENDING = 0\r\n")
            self.assertNotEqual(package.digest(first, "moq"), package.digest(second, "moq"))
            (second / "python/moq.py").write_bytes(b"PENDING = 0\n")
            (second / "go/rt/rt.go").write_bytes(b"package rt\n")
            self.assertNotEqual(package.digest(first, "moq"), package.digest(second, "moq"))
            (second / "go/rt/rt.go").write_bytes((first / "go/rt/rt.go").read_bytes())
            (second / "kotlin/moq.pro").write_bytes(b"")
            self.assertNotEqual(package.digest(first, "moq"), package.digest(second, "moq"))


class Go(unittest.TestCase):
    def test_versions_and_major_suffixes(self):
        self.assertEqual(package.go_version("1.0.0-rc.1"), "v1.0.0-rc.1")
        with self.assertRaises(SystemExit):
            package.go_version("1.0.0+build")
        package.check_major("moq.dev/moq-ffi", "v1.2.3")
        package.check_major("moq.dev/moq-ffi/v2", "v2.0.0")
        for module, version in [("moq.dev/moq-ffi", "v2.0.0"), ("moq.dev/moq-ffi/v3", "v2.0.0"), ("moq.dev/x/v2", "v1.0.0")]:
            with self.assertRaises(SystemExit):
                package.check_major(module, version)

    def test_zip_root_of_a_nested_module(self):
        self.assertEqual(package.zip_root("example.com/api/v2@v2.0.0-rc.1/rt/rt.go"), ("example.com/api/v2", "v2.0.0-rc.1"))
        with self.assertRaises(SystemExit):
            package.zip_root("rt/rt.go")

    def test_module_path_as_go_reads_it(self):
        with tempfile.TemporaryDirectory() as root:
            go = Path(root) / "go"
            go.mkdir()
            for text, want in [("module example.com/own/v2 // a release\n", "example.com/own/v2"),
                               ('module "example.com/q"\n', "example.com/q"),
                               ("// module wrong\nmodule example.com/s\n\ngo 1.24\n", "example.com/s"),
                               ('module ( // the app\n\t"example.com/app"\n)\n', "example.com/app")]:
                (go / "go.mod").write_text(text)
                self.assertEqual(package.go_module_path(root), want)

    def test_escapes_capitals(self):
        self.assertEqual(package.escape("github.com/Azure/x"), "github.com/!azure/x")

    def test_links_from_the_cgo_line(self):
        with tempfile.TemporaryDirectory() as root:
            root = export(Path(root))
            self.assertEqual(package.go_links(root, "moq", "x86_64-unknown-linux-gnu"), "-lgcc_s -lc")
            (root / "go/rt/rt.go").write_text("package rt\n")
            with self.assertRaises(SystemExit):
                package.go_links(root, "moq", "x86_64-unknown-linux-gnu")

    def test_module_as_a_proxy_serves_it(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            built = export(root / "export")
            (root / "LICENSE-MIT").write_text("MIT\n")
            # As the export writes it, with `\n` on every host, requiring this checkout's std module.
            (built / "go/go.mod").write_text(f"module moq.dev/moq-ffi/v2\n\ngo 1.24\n\nrequire {package.STD_GO} "
                                             f"v{package.std_version('go')}\n", newline="\n")
            facts = info(root, version="2.0.1")
            proxy = root / "proxy"
            main, *archives = package.go_modules(facts, built, go_libs(root), proxy)
            version = "v2.0.1"
            module = "moq.dev/moq-ffi/v2"
            self.assertEqual(main, proxy / module / "@v" / f"{version}.zip")
            self.assertEqual(json.loads(main.with_suffix(".info").read_text()), {"Version": version})
            self.assertEqual(main.with_name("list").read_text(), version + "\n")
            self.assertEqual(len(archives), len(package.GO_TARGETS))
            with zipfile.ZipFile(main) as z:
                prefix = f"{module}@{version}/"
                self.assertEqual(z.read(prefix + "go.mod"), main.with_suffix(".mod").read_bytes())
                # rust2-std's Go module, from this checkout's version, beside the archives.
                self.assertIn(f"\t{package.STD_GO} v{package.std_version('go')}\n", z.read(prefix + "go.mod").decode())
                self.assertNotIn(b"#cgo", z.read(prefix + "rt/rt.go"))
                self.assertFalse(any(n.endswith(".a") for n in z.namelist()))
                self.assertEqual(z.read(prefix + "rt/link_darwin_arm64.go").decode(),
                                 '//go:build darwin && !ios && arm64\n\npackage rt\n\n'
                                 'import _ "moq.dev/moq-ffi/internal/v2.0.1/darwin_arm64/v2"\n')
            for platform in package.GO_TARGETS.values():
                native = f"moq.dev/moq-ffi/internal/{version}/{platform}/v2"
                with zipfile.ZipFile(proxy / native / "@v" / f"{version}.zip") as z:
                    prefix = f"{native}@{version}/"
                    self.assertEqual({n.removeprefix(prefix) for n in z.namelist()},
                                     {"LICENSE-MIT", "go.mod", "archive.go", f"libmoq_{platform}.a"})
                    self.assertIn(f'LDFLAGS: ${{SRCDIR}}/libmoq_{platform}.a -lgcc_s -lc', z.read(prefix + "archive.go").decode())

            # A newer patch a caller pinned fails, since a tagged build checks only that the
            # checkout's version is tagged; an older one takes the checkout's.
            abi, _ = package.std_parts("go", package.std_version("go"))
            with mock.patch.object(package, "std_version", return_value=f"{abi}.2.0"):
                for patch in (3, 1):
                    (built / "go/go.mod").write_text(f"module moq.dev/moq-ffi/v2\n\ngo 1.24\n\n"
                                                     f"require {package.STD_GO} v{abi}.{patch}.0\n", newline="\n")
                    if patch > 2:
                        with self.assertRaisesRegex(SystemExit, "bump the rust2 pin"):
                            package.go_modules(facts, built, root / "libs", root / "pinned")
                        continue
                    older, *_ = package.go_modules(facts, built, root / "libs", root / "older")
                    mod = older.with_suffix(".mod").read_text()
                    self.assertIn(f"\t{package.STD_GO} v{abi}.2.0\n", mod)
                    self.assertEqual(mod.count(package.STD_GO), 1)

            # A normal consumer resolves requirements through the proxy, across all tags.
            consumer = root / "consumer"
            consumer.mkdir()
            (consumer / "go.mod").write_text(f"module consumer\n\ngo 1.24\n\nrequire {module} {version}\n")
            (consumer / "main.go").write_text(f'package main\n\nimport _ "{module}/rt"\n\nfunc main() {{}}\n')
            env = {**os.environ, "GOPROXY": proxy.as_uri(), "GOSUMDB": "off", "GOMODCACHE": str(root / "cache"),
                   "GOWORK": "off", "GOTOOLCHAIN": "local", "GOFLAGS": "", "GONOPROXY": "none"}
            subprocess.run(["go", "mod", "tidy"], cwd=consumer, env=env, check=True, capture_output=True)
            for archive in archives:
                self.assertTrue((root / "cache/cache/download" / archive.relative_to(proxy)).is_file(), archive)

            # The module ships exactly the libraries the runtime links.
            (root / "libs/libmoq_linux_arm64.a").unlink()
            with self.assertRaises(SystemExit):
                package.go_modules(facts, built, root / "libs", root / "other")
            (root / "libs/libmoq_linux_arm64.a").write_bytes(b"!<arch>\n")
            rt = built / "go/rt/rt.go"
            rt.write_text(rt.read_text().replace("#cgo ios,arm64", "// none"))
            with self.assertRaises(SystemExit):
                package.go_modules(facts, built, root / "libs", root / "third")

    def test_a_downgrade_links_its_own_releases_archive(self):
        # A host build, so no inherited target or cgo settings.
        go_env = {**{k: v for k, v in os.environ.items() if k not in ("GOOS", "GOARCH") and not k.startswith("CGO_")},
                  "GOWORK": "off", "GOTOOLCHAIN": "local", "GOFLAGS": ""}
        goos, goarch, cc = subprocess.run(["go", "env", "GOHOSTOS", "GOHOSTARCH", "CC"], env=go_env,
                                          capture_output=True, text=True, check=True).stdout.splitlines()
        host, cc = f"{goos}_{goarch}", shlex.split(cc)
        if (host not in package.GO_TARGETS.values() or not cc
                or shutil.which(cc[0]) is None or shutil.which("ar") is None):
            self.skipTest(f"builds a C archive for {host} with Go's C compiler and ar")
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            proxy = root / "proxy"
            module = "moq.dev/moq-ffi"
            # Two releases with the same header and different behavior.
            for version, answer in [("1.0.0", 1), ("1.1.0", 2)]:
                release = root / version
                built = export(release / "export")
                rt = built / "go/rt/rt.go"
                rt.write_text(rt.read_text().replace(" -lgcc_s -lc", "").replace(
                    "*/", "int moq_answer(void);\n*/") + "\nfunc Answer() int { return int(C.moq_answer()) }\n")
                libs = go_libs(release)
                (release / "answer.c").write_text(f"int moq_answer(void) {{ return {answer}; }}\n")
                subprocess.run([*cc, "-c", "-fPIC", "-o", release / "answer.o", release / "answer.c"], check=True)
                (libs / f"libmoq_{host}.a").unlink()
                subprocess.run(["ar", "rcs", libs / f"libmoq_{host}.a", release / "answer.o"], check=True)
                (release / "LICENSE-MIT").write_text("MIT\n")
                package.go_modules(info(release, version=version), built, libs, release / "proxy")
                # A proxy serving both, as a host appends each release's tree to its own.
                for path in (release / "proxy").rglob("*"):
                    if path.is_file():
                        into = proxy / path.relative_to(release / "proxy")
                        into.parent.mkdir(parents=True, exist_ok=True)
                        with into.open("ab") as f:
                            f.write(path.read_bytes())

            # rust2-std's Go module, which each binding requires, as its tag publishes it.
            package.write_go_module(package.STD_GO, f"v{package.std_version('go')}", package.std_go_files(), proxy,
                                    1_700_000_000)

            consumer = root / "consumer"
            consumer.mkdir()
            (consumer / "go.mod").write_text(f"module consumer\n\ngo 1.24\n\nrequire {module} v1.1.0\n")
            (consumer / "main.go").write_text(f'package main\n\nimport (\n\t"fmt"\n\n\t"{module}/rt"\n)\n\n'
                                              'func main() { fmt.Println(rt.Answer()) }\n')
            env = {**go_env, "GOPROXY": proxy.as_uri(), "GOSUMDB": "off", "GOMODCACHE": str(root / "cache"),
                   "GONOPROXY": "none", "CGO_ENABLED": "1"}

            def go(*args):
                return subprocess.run(["go", *args], cwd=consumer, env=env, check=True, capture_output=True, text=True).stdout

            go("mod", "tidy")
            self.assertEqual(go("run", "."), "2\n")
            go("get", f"{module}@v1.0.0")
            go("mod", "tidy")
            selected = go("list", "-m", "all")
            self.assertIn(f"{module}/internal/v1.0.0/{host} v1.0.0", selected)
            self.assertIn(f"{module} v1.0.0", selected.splitlines())
            self.assertNotIn(f"{module}/internal/v1.1.0/", selected)
            self.assertEqual(go("run", "."), "1\n")

    def test_refuses_names_a_case_folds_together(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            built = export(root / "export")
            (built / "go/RT.go").write_text("package rt\n")
            (built / "go/rt.go").write_text("package rt\n")
            if len(list((built / "go").glob("[Rr][Tt].go"))) != 2:
                self.skipTest("a case-insensitive file system holds one of the two names")
            with self.assertRaises(SystemExit):
                package.go_modules(info(root), built, go_libs(root), root / "proxy")


class Swift(unittest.TestCase):
    def test_linker_settings_by_platform(self):
        settings = package.linker_settings({
            "macos": "-framework Security -framework CoreFoundation -liconv -lSystem",
            "ios": "-framework Security -liconv -lSystem",
        })
        self.assertIn('.linkedFramework("Security")', settings)
        self.assertIn('.linkedFramework("CoreFoundation", .when(platforms: [.macOS]))', settings)
        self.assertIn('.linkedLibrary("iconv")', settings)

    def test_linker_settings_catalyst(self):
        settings = package.linker_settings({
            "macos": "-framework AppKit -lSystem",
            "ios": "-framework UIKit -lSystem",
            "maccatalyst": "-framework UIKit -lSystem",
        })
        self.assertIn('.linkedFramework("UIKit", .when(platforms: [.iOS, .macCatalyst]))', settings)
        self.assertIn('.linkedLibrary("System")', settings)

    def test_api_names(self):
        self.assertEqual(package.api_name("_stat"), "stat")
        self.assertEqual(package.api_name("_fstatat$INODE64"), "fstatat")
        self.assertEqual(package.api_name("_OBJC_CLASS_$_NSUserDefaults"), "OBJC_CLASS_$_NSUserDefaults")

    def test_required_apis(self):
        imports = "_fstat$INODE64\n_NSFileSystemFreeSize\n_NSURLCreationDateKey\n_memcpy\n"
        with mock.patch.object(package, "output", return_value=imports):
            self.assertEqual(package.required_apis("probe.dylib"), {
                "FileTimestamp": {"fstat", "NSURLCreationDateKey"},
                "DiskSpace": {"NSFileSystemFreeSize"},
            })
        with self.assertRaises(SystemExit) as raised:
            package.privacy_manifest("moq", {"DiskSpace": {"NSFileSystemFreeSize"}})
        self.assertIn("NSFileSystemFreeSize", str(raised.exception))

    def test_privacy_manifest_declares_reasons(self):
        found = {"FileTimestamp": {"fstat", "stat"}, "SystemBootTime": {"mach_absolute_time"}}
        plist = plistlib.loads(package.privacy_manifest("moq", found))
        self.assertEqual(plist, {"NSPrivacyAccessedAPITypes": [
            {"NSPrivacyAccessedAPIType": "NSPrivacyAccessedAPICategoryFileTimestamp",
             "NSPrivacyAccessedAPITypeReasons": ["C617.1", "3B52.1"]},
            {"NSPrivacyAccessedAPIType": "NSPrivacyAccessedAPICategorySystemBootTime",
             "NSPrivacyAccessedAPITypeReasons": ["35F9.1"]},
        ]})
        self.assertEqual(plistlib.loads(package.privacy_manifest("moq", {})), {"NSPrivacyAccessedAPITypes": []})

    def test_privacy_manifest_refuses_unknown_reasons(self):
        for category, api in (("DiskSpace", "statfs"), ("FileTimestamp or DiskSpace", "getattrlist"),
                              ("UserDefaults", "OBJC_CLASS_$_NSUserDefaults")):
            with self.assertRaises(SystemExit, msg=category) as raised:
                package.privacy_manifest("moq", {category: {api}, "FileTimestamp": {"stat"}})
            self.assertIn(api, str(raised.exception))

    def test_line_tables(self):
        def root(level):
            return ["--config", f'profile.release.debug="{level}"', "--config", 'profile.release.strip="none"']
        with tempfile.TemporaryDirectory() as raw, mock.patch.dict(os.environ):
            os.environ.pop("CARGO_PROFILE_RELEASE_DEBUG", None)
            os.environ.pop("CARGO_PROFILE_RELEASE_STRIP", None)
            manifest = Path(raw) / "Cargo.toml"
            manifest.write_text('[package]\nname = "x"\n')
            # Pinned even then, over a level a .cargo/config.toml may set.
            self.assertEqual(package.line_tables(manifest), root("line-tables-only"))
            for level in ("false", "0", '"none"', '"line-directives-only"'):
                manifest.write_text(f'[package]\nname = "x"\n\n[profile.release]\ndebug = {level}\n')
                self.assertEqual(package.line_tables(manifest), root("line-tables-only"), level)
            # A level holding them is kept, as cargo names it.
            for level, name in (("true", "full"), ("2", "full"), ('"full"', "full"), ("1", "limited"),
                                ('"limited"', "limited"), ('"line-tables-only"', "line-tables-only")):
                manifest.write_text(f'[package]\nname = "x"\n\n[profile.release]\ndebug = {level}\n')
                self.assertEqual(package.line_tables(manifest), root(name), level)
            for strip in ("true", '"symbols"', '"debuginfo"', "false", '"none"'):
                manifest.write_text(f'[package]\nname = "x"\n\n[profile.release]\ndebug = 1\nstrip = {strip}\n')
                self.assertEqual(package.line_tables(manifest), root("limited"), strip)
            # A package's strip would drop them from a shared library too.
            manifest.write_text('[package]\nname = "x"\n\n[profile.release]\ndebug = 1\n\n'
                                '[profile.release.package.x-ffi]\nstrip = "debuginfo"\ndebug = 0\n\n'
                                '[profile.release.package."*"]\nopt-level = 3\ndebug = 2\n')
            self.assertEqual(package.line_tables(manifest), [
                *root("limited"),
                "--config", 'profile.release.package."x-ffi".debug="line-tables-only"',
                "--config", 'profile.release.package."x-ffi".strip="none"'])
            # The environment overrides the profile, as it does for cargo.
            for level in ("0", "false", "none", "line-directives-only"):
                os.environ["CARGO_PROFILE_RELEASE_DEBUG"] = level
                self.assertEqual(package.line_tables(manifest)[:4], root("line-tables-only"), level)
            for level, name in (("1", "limited"), ("2", "full"), ("true", "full"), ("limited", "limited"),
                                ("full", "full"), ("line-tables-only", "line-tables-only")):
                os.environ["CARGO_PROFILE_RELEASE_DEBUG"] = level
                self.assertEqual(package.line_tables(manifest)[:4], root(name), level)

    def test_java_package(self):
        self.assertEqual(package.java_package("dev.moq.moq"), "dev.moq.moq")
        self.assertEqual(package.java_package("io.7mind.my-lib"), "io._7mind.my_lib")
        self.assertEqual(package.java_package("com.int.new"), "com.int_.new_")

    def test_main_classes(self):
        # javap's listing of kotlinc's classes: a suspend main's bridge, a companion's main that
        # is no entry point, a renamed file's vararg main, and another file's main.
        listing = """Compiled from "check.kt"
public final class x.Foo$Companion {
  public final void main();
}
Compiled from "check.kt"
public final class x.CheckKt {
  public static final java.lang.Object main(kotlin.coroutines.Continuation<? super kotlin.Unit>);
  public static void main(java.lang.String[]);
}
Compiled from "check.kt"
public final class y.z.Named {
  public static final void main(java.lang.String...);
}
Compiled from "other.kt"
public final class OtherKt {
  public static final void main(java.lang.String[]);
}
public final class rust2.check.Check extends android.app.Instrumentation {
  public static void main(java.lang.String[]);
}
"""
        self.assertEqual(package.main_classes(listing, "check.kt"), ["x.CheckKt", "y.z.Named"])
        self.assertEqual(package.main_classes(listing, "other.kt"), ["OtherKt"])
        self.assertEqual(package.main_classes(listing, "none.kt"), [])

    def test_unknown_linker_flags_fail(self):
        with self.assertRaises(SystemExit):
            package.linker_settings({"macos": "-Wl,-dead_strip"})

    def test_manifest(self):
        text = package.package_swift("Moq", "1.7.5", ['.linkedLibrary("iconv")'],
                                     '.binaryTarget(name: "MoqFFI", url: "https://x/MoqFFI.xcframework.zip", checksum: "00")',
                                     '.package(path: "../rust2-std-swift")')
        self.assertIn('platforms: [.macOS("13.0"), .iOS("16.0"), .macCatalyst("16.0")]', text)
        self.assertIn('.target(name: "MoqPrivacy", resources: [.copy("PrivacyInfo.xcprivacy")])', text)
        self.assertIn('exact: "1.7.5"', text)
        self.assertIn('.package(path: "../rust2-std-swift"),', text)
        self.assertIn('.product(name: "Rust2Std", package: "rust2-std-swift")', text)

    def test_released_manifest_takes_the_swift_std_packages_abi_line(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            (out / "package").mkdir()
            (out / "checksum.txt").write_text("00\n")
            (out / "swift.json").write_text(json.dumps({"collections": "1.7.5", "settings": [], "module": "Moq", "std": "0.1.4"}))
            package.release_manifest(out, "https://x/MoqFFI.xcframework.zip")
            text = (out / "package/Package.swift").read_text()
            self.assertIn(f'.package(url: "https://github.com/{package.STD_SWIFT_REPO}", "0.1.4"..<"0.2.0"),', text)
            # A local package's name is its directory's, which must be the repository's.
            framework, std = out / "MoqFFI.xcframework", out / "Rust2Std"
            with self.assertRaisesRegex(SystemExit, "unpack the std package as rust2-std-swift"):
                package.local_manifest(out / "swift.json", out / "package", framework, std)
            package.local_manifest(out / "swift.json", out / "package", framework, out / package.STD_SWIFT_PACKAGE)
            self.assertIn('.package(path: "../rust2-std-swift"),', (out / "package/Package.swift").read_text())


class Std(unittest.TestCase):
    def test_each_package_is_on_the_abi_line_its_header_declares(self):
        abi = package.std_abi(package.STD_FILES["c"]["include/rust2/std.h"].read_text(encoding="utf-8"))
        self.assertEqual(package.std_parts("c", package.std_version("c"))[0], abi)
        with tempfile.TemporaryDirectory() as tmp:
            versions = Path(tmp) / "std.json"
            versions.write_text(json.dumps({"c": f"0.{abi + 1}.0"}))
            with mock.patch.object(package, "STD_VERSIONS", versions):
                with self.assertRaisesRegex(SystemExit, f"not on std ABI {abi}'s line"):
                    package.std_version("c")
        for version in ("1.1.0", "0.1", "0.01.0", "0.1.0-rc.1"):
            with self.assertRaises(SystemExit, msg=version):
                package.std_parts("c", version)

    def test_an_export_takes_its_std_versions_abi_line(self):
        self.assertEqual(package.std_requirement("0.1.4"), ("0.1.4", "0.2.0"))
        self.assertEqual(package.std_requirement("0.0.3"), ("0.0.3", "0.0.4"))
        self.assertEqual(package.std_requirement("2.3.0"), ("2.3.0", "3.0.0"))

    def test_a_changed_package_needs_its_next_patch_against_release(self):
        # In a repository of its own holding the builder, as `just ci` runs it against release,
        # whose builder writes release's package to compare.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # std.cs, std.swift, and its module map for the base's builder, which writes every language's package; the C# and Swift packages'
            # own test covers it, so the mocked packages below leave it out.
            dart = ("rust2_std.dart", "ffi.dart", "src/std.dart")
            for path in ("ffi/release/package.py", "ffi/release/backend.py", "ffi/release/std.json", "ffi/runtime/std.h",
                         "ffi/runtime/std.hpp", "ffi/runtime/std.kt", "ffi/runtime/types.kt", "ffi/runtime/std.py",
                         "ffi/runtime/std.cs", "ffi/runtime/std.swift",
                         "ffi/runtime/module.modulemap", "LICENSE-APACHE", "LICENSE-MIT",
                         *(f"ffi/runtime/rust2_std/{d}" for d in dart),
                         *(f"{package.STD_GO_DIR}/{name}" for name in package.std_go_files())):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(package.ROOT / path, root / path)
            versions, header, license = root / "ffi/release/std.json", root / "ffi/runtime/std.h", root / "LICENSE-MIT"
            kotlin, module = root / "ffi/runtime/types.kt", root / "ffi/runtime/std.py"
            version = package.std_version("c")
            abi, patch = package.std_parts("c", version)
            std_dart = root / "ffi/runtime/rust2_std/src/std.dart"
            expected = {"c": version, "dart": package.std_version("dart"), "go": package.std_version("go"),
                        "kotlin": package.std_version("kotlin"),
                        "python": package.std_version("python")}

            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
                               cwd=root, check=True, capture_output=True)

            git("init", "-q")
            git("add", ".")
            git("commit", "-q", "-m", "base")
            files = {"c": {"include/rust2/std.h": header, "include/rust2/std.hpp": root / "ffi/runtime/std.hpp"},
                     "dart": {f"lib/{d}": root / "ffi/runtime/rust2_std" / d for d in dart},
                     "kotlin": {"rust2/std/std.kt": root / "ffi/runtime/std.kt", "rust2/std/types.kt": kotlin},
                     "python": {"rust2_std/__init__.py": module}}
            # The base's builder writes the same packages each time a commit is checked, so each
            # commit's build, a C# compile among them, runs once rather than once per check.
            builds, build, built = Path(self.enterContext(tempfile.TemporaryDirectory())), package.std_built_at, {}

            def built_once(base, _tmp):
                commit = subprocess.run(["git", "rev-parse", "--verify", f"{base}^{{commit}}"], cwd=root, check=True,
                                        capture_output=True, text=True).stdout.strip()
                if commit not in built:
                    (builds / commit).mkdir()
                    built[commit] = build(base, builds / commit)
                return built[commit]

            with (mock.patch.object(package, "ROOT", root), mock.patch.object(package, "STD_VERSIONS", versions),
                  mock.patch.object(package, "STD_FILES", files), mock.patch.object(package, "STD_EXPORTED", ()),
                  mock.patch.object(package, "std_built_at", built_once)):
                self.assertEqual(package.std_check("HEAD"), expected)
                # Bytes, so a Windows checkout's line endings stay as they are.
                for changed, name, language in ((header, "include/rust2/std.h", "c"),
                                                (std_dart, "lib/src/std.dart", "dart"),
                                                (kotlin, "rust2/std/types.kt", "kotlin"),
                                                (module, "rust2_std/__init__.py", "python"),
                                                (license, "LICENSE-MIT", "c")):
                    original = changed.read_bytes()
                    changed.write_bytes(original + b"\n")
                    if changed == license:
                        # The Go module holds a copy, which must change with it.
                        shutil.copy(license, root / package.STD_GO_DIR / "LICENSE-MIT")
                    with self.assertRaisesRegex(SystemExit, rf"{language} std package changes \([^)]*{name}[^)]*\) "
                                                            "under [0-9.]+, the version HEAD holds"):
                        package.std_check("HEAD")
                    self.assertEqual(package.std_check(), expected)
                    changed.write_bytes(original)
                    shutil.copy(license, root / package.STD_GO_DIR / "LICENSE-MIT")
                # A checkout with `core.autocrlf` gives CRLF files, which ship as git holds them.
                for changed in (license, std_dart, kotlin, module):
                    original = changed.read_bytes()
                    changed.write_bytes(original.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n"))
                    self.assertEqual(package.std_check("HEAD"), expected)
                    changed.write_bytes(original)
                # The next patch, which release lacks, changes freely, on main or as a backport.
                bumped = {**expected, "c": f"0.{abi}.{patch + 1}"}
                header.write_bytes(header.read_bytes() + b"\n")
                versions.write_text(json.dumps(bumped))
                self.assertEqual(package.std_check("HEAD"), bumped)
                git("commit", "-qam", "next")
                versions.write_text(json.dumps(expected))
                with self.assertRaisesRegex(SystemExit, f"older than 0.{abi}.{patch + 1}, which HEAD holds"):
                    package.std_check("HEAD")
                # A missing release would pass every version as unreleased.
                with self.assertRaisesRegex(SystemExit, "origin/release names no commit"):
                    package.std_check("origin/release")

    def test_a_changed_web_package_needs_its_next_patch_against_release(self):
        # The base's record of what npm's package holds stands in for the package its exporter wrote.
        read = b"export declare function bytesRead(n: number): number;\n"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            record = root / "ffi/release/std"
            record.mkdir(parents=True)
            (record / "web.d.ts").write_bytes(read)
            (record / "web.json").write_bytes(b'{"std.js": "0"}\n')

            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
                               cwd=root, check=True, capture_output=True)

            git("init", "-q")
            git("add", ".")
            git("commit", "-q", "-m", "base")
            with mock.patch.object(package, "ROOT", root), mock.patch.object(package, "STD_WEB", record):
                package.std_web_check("HEAD", "0.1.0", "0.1.0")
                # Under the version release holds, nothing changes.
                (record / "web.json").write_bytes(b'{"std.js": "1"}\n')
                with self.assertRaisesRegex(SystemExit, r"changes \(web\.json\) under 0\.1\.0, the version HEAD holds"):
                    package.std_web_check("HEAD", "0.1.0", "0.1.0")
                package.std_web_check("HEAD", "0.1.1", "0.1.0")
                for decl, compatible in [
                    (b"export {};\n", False),
                    (read.replace(b"n: number", b"n: string"), False),
                    (read + b"export declare const added: number;\n", True),
                    (read.replace(b"n: number", b"n: number, end?: number"), True),
                ]:
                    with self.subTest(decl=decl):
                        (record / "web.d.ts").write_bytes(decl)
                        if compatible:
                            package.std_web_check("HEAD", "0.1.1", "0.1.0")
                        else:
                            with self.assertRaisesRegex(SystemExit, "bytesRead"):
                                package.std_web_check("HEAD", "0.1.1", "0.1.0")
                # A new ABI may break its callers.
                package.std_web_check("HEAD", "0.2.0", "0.1.0")
                # Callers hold what release holds, which a new patch must keep.
                added = read + b"export declare const added: number;\n"
                (record / "web.d.ts").write_bytes(added)
                git("commit", "-qam", "added")
                package.std_web_check("HEAD", "0.1.2", "0.1.1")
                (record / "web.d.ts").write_bytes(read)
                with self.assertRaisesRegex(SystemExit, "added"):
                    package.std_web_check("HEAD", "0.1.2", "0.1.1")

    def test_web_publishes_only_the_recorded_files(self):
        def tarball(files, extra=(), form=tarfile.PAX_FORMAT):
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode="w:gz", format=form) as tar:
                for name, contents in files.items():
                    member = tarfile.TarInfo(name if "/" in name else f"package/{name}")
                    member.size = len(contents)
                    tar.addfile(member, io.BytesIO(contents))
                for member in extra:
                    tar.addfile(member, io.BytesIO(b"x" * member.size))
            return data.getvalue()

        recorded = {"std.d.ts": b"export {};\n", "std.js": b"export {};\n"}
        packed = tarball(recorded)
        changed = tarball({**recorded, "std.js": b"export const x = 1;\n"})
        version = package.std_version("web")

        def registry(versions, data=b"", tags=None):
            def urlopen(request, timeout):
                url = request if isinstance(request, str) else request.full_url
                if url != "https://registry.npmjs.org/@rust2%2Fstd":
                    return io.BytesIO(data)
                if versions is None:
                    raise urllib.error.HTTPError(url, 404, "Not Found", {}, io.BytesIO())
                return io.BytesIO(json.dumps({"versions": versions, "dist-tags": tags or {}}).encode())
            return mock.patch.object(package.urllib.request, "urlopen", urlopen)

        def hosted(data, integrity=None):
            digest = base64.b64encode(hashlib.sha512(data).digest()).decode()
            dist = {"tarball": "https://registry.npmjs.org/t.tgz", "integrity": integrity or f"sha512-{digest}"}
            return registry({version: {"dist": dist}}, data)

        link = tarfile.TarInfo("package/extra.js")
        link.type, link.linkname = tarfile.SYMTYPE, "/etc/passwd"
        # Sparse, which npm skips: GNU's type, and PAX's headers on an ordinary type.
        gnu = tarfile.TarInfo("package/extra.js")
        gnu.type, gnu.size = tarfile.GNUTYPE_SPARSE, 1
        pax = tarfile.TarInfo("package/extra.js")
        pax.size, pax.pax_headers = 1, {"GNU.sparse.size": "1", "GNU.sparse.numblocks": "1",
                                        "GNU.sparse.offset": "0", "GNU.sparse.numbytes": "1"}
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(package, "STD_WEB", Path(tmp)), \
                mock.patch.dict(os.environ, {"UPDATE_EXPECT": "1"}):
            package.std_web_record(packed, "packed", update=True)
            self.assertEqual((Path(tmp) / "web.d.ts").read_bytes(), b"export {};\n")
            package.std_web_record(packed, "packed")
            with self.assertRaisesRegex(SystemExit, "changed packs other files"):
                package.std_web_record(changed, "changed")
            # npm publishes the tarball whole, so an entry the record cannot name fails.
            for bad, message in [
                (tarball(recorded, [link]), "package/extra.js, which is no ordinary file"),
                (tarball(recorded, [gnu], tarfile.GNU_FORMAT), "package/extra.js, which is no ordinary file"),
                (tarball(recorded, [pax]), "package/extra.js, which is no ordinary file"),
                (tarball({**recorded, "package/std.js": b"export const x = 1;\n"}), "package/std.js twice"),
                (tarball({**recorded, "package/../x.js": b""}), "package/../x.js, which is no ordinary file"),
                (tarball({**recorded, "other/x.js": b""}), "other/x.js, which is no ordinary file"),
            ]:
                with self.subTest(message=message), self.assertRaisesRegex(SystemExit, re.escape(message)):
                    package.std_web_record(bad, "bad")
            with registry(None):
                self.assertEqual(package.std_npm(), "new")
            with registry({"0.0.1": {}}):
                self.assertEqual(package.std_npm(), "new")
            # A version that passes no tag npm holds, a skipped patch or an older ABI line's backport,
            # publishes under a tag that moves no tag back, so npm accepts it and latest stays.
            abi, patch = package.std_parts("web", version)
            ours = f"0.{abi}.{patch}"
            for tags, tag in [({}, "latest"), ({"latest": ours}, "latest"), ({"latest": f"0.{abi - 1}.9"}, "latest"),
                              ({"latest": f"0.{abi}.{patch + 1}"}, f"abi-{abi}"), ({"latest": f"0.{abi + 1}.0"}, f"abi-{abi}"),
                              ({"latest": f"0.{abi + 1}.0", f"abi-{abi}": f"0.{abi}.{patch + 1}"}, "recovered"),
                              ({"latest": f"0.{abi + 1}.0", f"abi-{abi}": f"0.{abi}.{patch}"}, f"abi-{abi}")]:
                with self.subTest(tags=tags), registry({}, tags=tags):
                    self.assertEqual(package.std_npm_tag(), tag)
            with registry(None):
                self.assertEqual(package.std_npm_tag(), "latest")
            with registry({}, tags={"latest": "1.0.0"}), self.assertRaisesRegex(SystemExit, "is not 0.<ABI>.<patch>"):
                package.std_npm_tag()
            with mock.patch.object(package.urllib.request, "urlopen", side_effect=urllib.error.URLError("down")), \
                    self.assertRaises(urllib.error.URLError):
                package.std_npm_tag()
            with hosted(packed):
                self.assertEqual(package.std_npm(), "published")
            # Even under UPDATE_EXPECT, npm's copy is compared, never recorded.
            with hosted(changed), self.assertRaisesRegex(SystemExit, "other files"):
                package.std_npm()
            self.assertEqual(json.loads((Path(tmp) / "web.json").read_text())["std.js"],
                             hashlib.sha256(b"export {};\n").hexdigest())
            with hosted(packed, "sha512-AAAA"), self.assertRaisesRegex(SystemExit, "integrity"):
                package.std_npm()

    def test_web_callers_use_the_replacement_class_and_brand(self):
        previous = (b"declare const brand: unique symbol;\n"
                    b"export type Offset = number & { readonly [brand]: true };\n"
                    b"export declare class Bytes { #private; private constructor(); at(index: number): number; }\n"
                    b"export declare function bytesRead(b: Bytes, offset: Offset): number;\n")
        package.std_web_compatible(previous, previous.replace(b"offset: Offset)", b"offset: Offset, end?: number)"), "0.1.2", "0.1.1")
        with self.assertRaisesRegex(SystemExit, r"index|number"):
            package.std_web_compatible(previous, previous.replace(b"at(index: number)", b"at(index: 1)"), "0.1.2", "0.1.1")

    def test_web_callers_can_still_name_construct_and_mutate_types(self):
        previous = b"export type Place<T = number> = { v: T, label?: string };"
        for candidate in (previous.replace(b"v: T", b"readonly v: T"), previous.replace(b", label?: string", b""),
                          previous.replace(b" = number", b""), previous.replace(b"export type", b"type")):
            with self.subTest(candidate=candidate), self.assertRaisesRegex(SystemExit, "Place"):
                package.std_web_compatible(previous, candidate, "0.1.2", "0.1.1")

    def test_a_tagged_build_needs_a_released_c_package_in_its_range(self):
        version = package.std_version("c")
        abi, patch = package.std_parts("c", version)

        def releases(*tags, asset=True):
            return json.dumps([[{"tag_name": t, "draft": False,
                                 "assets": [{"name": f"rust2-std-{t.removeprefix('rust2-std-c-v')}.tar.gz"}] if asset else []}
                                for t in tags]])

        newer = f"rust2-std-c-v0.{abi}.{patch + 1}"
        for found, published in ((releases(f"rust2-std-c-v{version}"), f"rust2-std-c-v{version}"),
                                 (releases("moq-v1.0.0", newer), newer)):
            with mock.patch.object(package, "output", return_value=found):
                self.assertEqual(package.std_published_c("kixel-ai/rust2"), published)
        for found in (releases(), releases(f"rust2-std-c-v0.{abi + 1}.0"), releases(f"rust2-std-c-v{version}", asset=False),
                      *([releases(f"rust2-std-c-v0.{abi}.{patch - 1}")] if patch else [])):
            with mock.patch.object(package, "output", return_value=found):
                with self.assertRaisesRegex(SystemExit, "has released no C std package"):
                    package.std_published_c("kixel-ai/rust2")

    def test_a_tagged_build_needs_a_python_package_on_pypi_in_its_range(self):
        version = package.std_version("python")
        abi, patch = package.std_parts("python", version)

        def wheels(*versions):
            return {f"rust2_std-{v}-py3-none-any.whl": ("0" * 64, False) for v in versions}

        for hosted, found in ((wheels(version), version), (wheels(f"0.{abi}.{patch + 1}"), f"0.{abi}.{patch + 1}")):
            with mock.patch.object(package, "pypi_files", return_value=hosted):
                self.assertEqual(package.std_published_python(), f"rust2-std {found} on PyPI")
        yanked = {f"rust2_std-{version}-py3-none-any.whl": ("0" * 64, True)}
        for hosted in ({}, wheels(f"0.{abi + 1}.0"), {f"rust2_std-{version}.tar.gz": ("0" * 64, False)}, yanked,
                       *([wheels(f"0.{abi}.{patch - 1}")] if patch else [])):
            with mock.patch.object(package, "pypi_files", return_value=hosted):
                with self.assertRaisesRegex(SystemExit, "PyPI holds no rust2-std"):
                    package.std_published_python()

    def test_a_tagged_build_needs_a_swift_tag_in_its_range(self):
        version = package.std_version("swift")
        abi, patch = package.std_parts("swift", version)

        def tags(*names):
            return "".join(f"{'0' * 40}\trefs/tags/{n}\n{'1' * 40}\trefs/tags/{n}^{{}}\n" for n in names)

        newer = f"0.{abi}.{patch + 1}"
        for listing, found in ((tags(version), version), (tags("v9", newer), newer)):
            with mock.patch.object(package, "output", return_value=listing):
                self.assertEqual(package.std_published_swift(), f"{package.STD_SWIFT_REPO} {found}")
        for listing in ("", tags(f"0.{abi + 1}.0"), tags(f"v{version}"), *([tags(f"0.{abi}.{patch - 1}")] if patch else [])):
            with mock.patch.object(package, "output", return_value=listing):
                with self.assertRaisesRegex(SystemExit, "holds no tag"):
                    package.std_published_swift()

    def test_std_yml_uploads_only_a_wheel_pypi_lacks(self):
        with tempfile.TemporaryDirectory() as tmp:
            wheel = package.std_python(Path(tmp))
            digest = hashlib.sha256(wheel.read_bytes()).hexdigest()
            for hosted, state in (({}, "new"), ({wheel.name: (digest, False)}, "published")):
                with mock.patch.object(package, "pypi_files", return_value=hosted):
                    self.assertEqual(package.std_pypi(wheel), state)
            # A yanked file keeps its name, which PyPI takes no second upload of.
            for other in (("0" * 64, False), ("0" * 64, True)):
                with mock.patch.object(package, "pypi_files", return_value={wheel.name: other}):
                    with self.assertRaisesRegex(SystemExit, "PyPI hosts another"):
                        package.std_pypi(wheel)

    def test_the_python_package_is_a_typed_pure_wheel(self):
        version = package.std_version("python")
        with tempfile.TemporaryDirectory() as tmp:
            wheel = package.std_python(Path(tmp))
            again = package.std_python(Path(tmp) / "again")
            self.assertEqual(wheel.read_bytes(), again.read_bytes())
            self.assertEqual(wheel.name, f"rust2_std-{version}-py3-none-any.whl")
            package.check_wheel(wheel)
            info = f"rust2_std-{version}.dist-info"
            with zipfile.ZipFile(wheel) as archive:
                self.assertEqual(set(archive.namelist()), {
                    "rust2_std/__init__.py", "rust2_std/py.typed", f"{info}/licenses/LICENSE-APACHE",
                    f"{info}/licenses/LICENSE-MIT", f"{info}/METADATA", f"{info}/WHEEL", f"{info}/RECORD"})
                meta = archive.read(f"{info}/METADATA").decode()
                module = archive.read("rust2_std/__init__.py")
            self.assertIn(f"Name: rust2-std\nVersion: {version}\n", meta)
            self.assertIn(f"Requires-Python: >=3.{package.STD_PYTHON_FLOOR}\n", meta)
            self.assertEqual(module, package.STD_FILES["python"]["rust2_std/__init__.py"].read_bytes().replace(b"\r\n", b"\n"))

    def test_the_python_package_declares_the_abi(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "std.py"
            source.write_text("ABI = 999\n")
            with mock.patch.object(package, "STD_FILES", {**package.STD_FILES, "python": {"rust2_std/__init__.py": source}}):
                with self.assertRaisesRegex(SystemExit, "declares no ABI"):
                    package.std_version("python")

    def test_the_kotlin_package_declares_the_abi(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "std.kt"
            source.write_text("val ABI: Int = 999\n")
            files = {**package.STD_FILES, "kotlin": {**package.STD_FILES["kotlin"], "rust2/std/std.kt": source}}
            with mock.patch.object(package, "STD_FILES", files):
                with self.assertRaisesRegex(SystemExit, "declares no ABI"):
                    package.std_version("kotlin")

    def test_the_kotlin_package_checks_as_its_sources(self):
        version = package.std_version("kotlin")
        with tempfile.TemporaryDirectory() as tmp:
            jar = package.std_kotlin(Path(tmp))
            again = package.std_kotlin(Path(tmp) / "again")
            self.assertEqual(jar.read_bytes(), again.read_bytes())
            self.assertEqual(jar.name, f"rust2-std-{version}-sources.jar")
            with zipfile.ZipFile(jar) as archive:
                self.assertEqual(archive.namelist(), ["rust2/std/std.kt", "rust2/std/types.kt", "META-INF/LICENSE-APACHE",
                                                      "META-INF/LICENSE-MIT"])
                self.assertEqual(archive.read("rust2/std/std.kt"),
                                 package.STD_FILES["kotlin"]["rust2/std/std.kt"].read_bytes().replace(b"\r\n", b"\n"))

    def test_the_kotlin_pom_states_what_central_requires(self):
        version = package.std_version("kotlin")
        root = xml.etree.ElementTree.fromstring(package.std_kotlin_pom(version))
        ns = {"m": "http://maven.apache.org/POM/4.0.0"}
        get = lambda path: [e.text for e in root.findall(path, ns)]  # noqa: E731
        self.assertEqual(get("m:groupId") + get("m:artifactId") + get("m:version") + get("m:packaging"),
                         ["ai.kixel", "rust2-std", version, "jar"])
        for field in ("m:name", "m:description", "m:url", "m:licenses/m:license/m:name", "m:developers/m:developer/m:name",
                      "m:scm/m:connection"):
            self.assertTrue(get(field) and all(get(field)), field)
        self.assertEqual(get("m:dependencies/m:dependency/m:artifactId"), ["kotlin-stdlib"])
        metadata = xml.etree.ElementTree.fromstring(package.maven_metadata("ai.kixel", "rust2-std", version))
        self.assertEqual([e.text for e in metadata.findall("versioning/versions/version")], [version])

    def test_std_yml_publishes_only_a_kotlin_version_central_lacks(self):
        version = package.std_version("kotlin")
        pom = f"{package.CENTRAL}/ai/kixel/rust2-std/{version}/rust2-std-{version}.pom"
        portal = f"{package.PORTAL}/published?namespace=ai.kixel&name=rust2-std&version={version}"
        token = "Bearer " + base64.b64encode(b"user:secret").decode()
        env = {"MAVEN_CENTRAL_USERNAME": "user", "MAVEN_CENTRAL_PASSWORD": "secret"}

        def central(mirror, answer):
            def fetch(url, headers=None):
                if url == pom:
                    return mirror
                self.assertEqual((url, headers), (portal, {"Authorization": token}))
                return answer
            return fetch

        with mock.patch.dict(os.environ, env):
            # The mirror's copy answers without the Portal, and the Portal's flag answers
            # for a version the mirror lags on, never repo1.maven.org.
            for mirror, answer, state in ((b"<project/>", None, "published"), (None, b'{"published": true}', "published"),
                                          (None, b'{"published": false}', "new")):
                with mock.patch.object(package, "fetch_found", side_effect=central(mirror, answer)) as fetched:
                    self.assertEqual(package.std_central(), state)
                self.assertNotIn("repo1.maven.org", " ".join(call.args[0] for call in fetched.call_args_list))
            # An answer the Portal gives wrongly, or does not give, never reads as new.
            for answer in (None, b"{}", b"[]", b"<html>", b'{"published": "no"}'):
                with mock.patch.object(package, "fetch_found", side_effect=central(None, answer)):
                    with self.assertRaisesRegex(SystemExit, "no published flag"):
                        package.std_central()

    def test_std_central_fails_when_the_portal_cannot_answer(self):
        def urlopen(request, timeout):
            if request.full_url.startswith(package.CENTRAL):
                raise urllib.error.HTTPError(request.full_url, 404, "Not Found", {}, io.BytesIO())
            self.assertIn("Bearer ", request.get_header("Authorization"))
            self.assertNotIn("Authorization", request.headers)
            raise error

        for error, message in ((urllib.error.HTTPError("https://x", 429, "Too Many Requests", {}, io.BytesIO()), "answered 429"),
                               (urllib.error.URLError("refused"), "is unreachable")):
            with mock.patch.dict(os.environ, {"MAVEN_CENTRAL_USERNAME": "u", "MAVEN_CENTRAL_PASSWORD": "p"}):
                with mock.patch.object(package.urllib.request, "urlopen", side_effect=urlopen):
                    with self.assertRaisesRegex(SystemExit, message):
                        package.std_central()

    def test_std_central_needs_the_portal_token_for_a_version_the_mirror_lacks(self):
        with mock.patch.object(package, "fetch_found", return_value=None):
            with mock.patch.dict(os.environ, clear=True):
                with self.assertRaisesRegex(SystemExit, "MAVEN_CENTRAL_USERNAME is unset"):
                    package.std_central()

    def test_a_tagged_build_needs_a_kotlin_package_on_central_in_its_range(self):
        version = package.std_version("kotlin")
        abi, patch = package.std_parts("kotlin", version)

        def metadata(*versions):
            return ("<metadata><versioning><versions>" + "".join(f"<version>{v}</version>" for v in versions)
                    + "</versions></versioning></metadata>").encode()

        for served, found in ((metadata(version), version), (metadata(version, f"0.{abi}.{patch + 1}"), f"0.{abi}.{patch + 1}")):
            with mock.patch.object(package, "fetch_found", return_value=served):
                self.assertEqual(package.std_central_published(), f"ai.kixel:rust2-std:{found} on Central")
        for served in (None, metadata(f"0.{abi + 1}.0"), *([metadata(f"0.{abi}.{patch - 1}")] if patch else [])):
            with mock.patch.object(package, "fetch_found", return_value=served):
                with self.assertRaisesRegex(SystemExit, "Central serves no ai.kixel:rust2-std"):
                    package.std_central_published()
    def test_a_changed_go_module_needs_its_next_patch_against_release(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for path in ("ffi/release/std.json", "ffi/runtime/std.h", "LICENSE-APACHE", "LICENSE-MIT",
                         *(f"{package.STD_GO_DIR}/{name}" for name in package.std_go_files())):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(package.ROOT / path, root / path)
            versions, module = root / "ffi/release/std.json", root / package.STD_GO_DIR
            version = package.std_version("go")
            abi, patch = package.std_parts("go", version)

            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
                               cwd=root, check=True, capture_output=True)

            git("init", "-q")
            git("add", ".")
            git("commit", "-q", "-m", "base")
            files = {"c": {"include/rust2/std.h": root / "ffi/runtime/std.h"}}
            with (mock.patch.object(package, "ROOT", root), mock.patch.object(package, "STD_VERSIONS", versions),
                  mock.patch.object(package, "STD_FILES", files),
                  mock.patch.object(package, "std_built_at", lambda *_: {"c": package.std_c(root / "c")}),
                  mock.patch.object(package, "STD_EXPORTED", ())):
                self.assertEqual(package.std_check("HEAD")["go"], version)
                source = module / "std.go"
                original = source.read_bytes()
                source.write_bytes(original + b"\n")
                with self.assertRaisesRegex(SystemExit, r"go std package changes \(std.go\) under [0-9.]+, the version HEAD"):
                    package.std_check("HEAD")
                versions.write_text(json.dumps({**json.loads(versions.read_text()), "go": f"{abi}.{patch + 1}.0"}))
                self.assertEqual(package.std_check("HEAD")["go"], f"{abi}.{patch + 1}.0")
                # What a tag publishes must be the module the exports import, of std.h's ABI.
                source.write_bytes(original.replace(f"const ABI = {abi}\n".encode(), f"const ABI = {abi + 1}\n".encode()))
                with self.assertRaisesRegex(SystemExit, "must declare const ABI"):
                    package.std_check()
                source.write_bytes(original)
                (module / "LICENSE-MIT").write_text("other\n")
                with self.assertRaisesRegex(SystemExit, "LICENSE-MIT must be a copy"):
                    package.std_check()
                shutil.copy(package.ROOT / "LICENSE-MIT", module / "LICENSE-MIT")
                # rust2.kixel.ai must name the module to the go command.
                with mock.patch.object(package, "STD_GO_SITE", root / "site"):
                    with self.assertRaisesRegex(SystemExit, "must hold <meta name=\"go-import\""):
                        package.std_check()

    def test_a_tagged_build_needs_its_exact_go_module_on_the_mirror(self):
        version = package.std_version("go")
        url = f"https://proxy.golang.org/{package.STD_GO}/@v/v{version}.info"
        asked = []

        def serves(*codes):
            def urlopen(request, timeout):
                asked.append(request)
                if codes:
                    raise urllib.error.HTTPError(request, codes[0], "", {}, None)
                return contextlib.nullcontext()
            return urlopen

        with mock.patch.object(package.urllib.request, "urlopen", serves()):
            self.assertEqual(package.std_published_go(), f"{package.STD_GO} v{version}")
        self.assertEqual(asked, [url])
        # The mirror lacks it while the tag or rust2.kixel.ai's page is missing; another
        # failure is not that, and stays loud as it is.
        for code in (404, 410):
            with mock.patch.object(package.urllib.request, "urlopen", serves(code)):
                with self.assertRaisesRegex(SystemExit, "does not serve"):
                    package.std_published_go()
        with mock.patch.object(package.urllib.request, "urlopen", serves(500)):
            with self.assertRaises(urllib.error.HTTPError):
                package.std_published_go()

    def test_the_c_package_is_the_headers_found_three_ways(self):
        with tempfile.TemporaryDirectory() as tmp:
            archive = package.std_c(Path(tmp))
            again = package.std_c(Path(tmp) / "again")
            self.assertEqual(archive.read_bytes(), again.read_bytes())
            with tarfile.open(archive) as tar:
                names = set(tar.getnames())
            root = f"rust2-std-{package.std_version('c')}"
            for path in ("include/rust2/std.h", "include/rust2/std.hpp", "lib/cmake/rust2_std/rust2_std-config.cmake",
                         "lib/cps/rust2_std.cps", "lib/pkgconfig/rust2_std.pc", "LICENSE-MIT"):
                self.assertIn(f"{root}/{path}", names)

    def test_the_csharp_package_is_the_assembly_for_each_framework(self):
        version = package.std_version("csharp")
        with tempfile.TemporaryDirectory() as tmp:
            nupkg = package.std_csharp(Path(tmp))
            self.assertEqual(nupkg.name, f"Rust2.Std.{version}.nupkg")
            self.assertEqual(nupkg.read_bytes(), package.std_csharp(Path(tmp) / "again").read_bytes())
            with zipfile.ZipFile(nupkg) as archive:
                names = set(archive.namelist())
                nuspec = archive.read("Rust2.Std.nuspec").decode()
            for framework in ("net10.0", "netstandard2.1"):
                self.assertIn(f"lib/{framework}/Rust2.Std.dll", names)
                self.assertIn(f"lib/{framework}/Rust2.Std.xml", names)
            self.assertLessEqual({"[Content_Types].xml", "_rels/.rels", "LICENSE-MIT", "LICENSE-APACHE"}, names)
            self.assertIn(f"<version>{version}</version>", nuspec)
            self.assertIn('<license type="expression">MIT OR Apache-2.0</license>', nuspec)
            # A runtime declaring another ABI than std.h's is refused, as its package's version would lie.
            source = Path(tmp) / "std.cs"
            text = package.STD_FILES["csharp"]["std.cs"].read_text(encoding="utf-8")
            abi, _ = package.std_parts("csharp", version)
            source.write_text(text.replace(f"public static readonly uint Abi = {abi};", f"public static readonly uint Abi = {abi + 1};"))
            with mock.patch.object(package, "STD_FILES", {**package.STD_FILES, "csharp": {"std.cs": source}}):
                with self.assertRaisesRegex(SystemExit, f"holds std ABI {abi + 1}, and std.h {abi}"):
                    package.std_csharp(Path(tmp) / "mismatched")

    def test_the_dart_package_is_its_library_and_what_pub_asks_for(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = package.std_dart(Path(tmp))
            again = package.std_dart(Path(tmp) / "again")
            self.assertEqual(package.package_files(root, again),
                             {path: (data, data) for path, (data, _) in package.package_files(root, root).items()})
            self.assertEqual(set(package.package_files(root, root)),
                             {"lib/rust2_std.dart", "lib/ffi.dart", "lib/src/std.dart", "pubspec.yaml", "LICENSE", "README.md"})
            self.assertIn(f"\nversion: {package.std_version('dart')}\n", (root / "pubspec.yaml").read_text(encoding="utf-8"))
            # Its stdAbi is the line's: a binding checks its library against it.
            with tempfile.TemporaryDirectory() as other:
                source = Path(other) / "std.dart"
                source.write_text(package.STD_FILES["dart"]["lib/src/std.dart"].read_text(encoding="utf-8")
                                  .replace("\nconst stdAbi = ", "\nconst stdAbi = 9"), encoding="utf-8")
                files = {**package.STD_FILES, "dart": {**package.STD_FILES["dart"], "lib/src/std.dart": source}}
                with mock.patch.object(package, "STD_FILES", files), self.assertRaisesRegex(SystemExit, "declares no stdAbi"):
                    package.std_version("dart")


    def test_the_swift_package_is_rust2_std_over_std_hs_module(self):
        with tempfile.TemporaryDirectory() as tmp:
            archive = package.std_swift(Path(tmp))
            again = package.std_swift(Path(tmp) / "again")
            self.assertEqual(archive.read_bytes(), again.read_bytes())
            self.assertEqual(archive.name, f"rust2-std-swift-{package.std_version('swift')}.tar.gz")
            with tarfile.open(archive) as tar:
                names = set(tar.getnames())
                manifest = tar.extractfile("rust2-std-swift/Package.swift").read().decode()
                modulemap = tar.extractfile("rust2-std-swift/Sources/CRust2Std/include/module.modulemap").read().decode()
            for path in ("Sources/Rust2Std/std.swift", "Sources/CRust2Std/include/rust2/std.h", "Sources/CRust2Std/std.c",
                         "LICENSE-MIT"):
                self.assertIn(f"rust2-std-swift/{path}", names)
            self.assertIn('products: [.library(name: "Rust2Std", targets: ["Rust2Std"])]', manifest)
            self.assertIn('header "rust2/std.h"', modulemap)

    def test_std_yml_pushes_the_swift_package_where_exports_resolve_it(self):
        workflow = (package.ROOT / ".github/workflows/std.yml").read_text(encoding="utf-8")
        self.assertIn(f"MIRROR: {package.STD_SWIFT_REPO}\n", workflow)
        # The App token reaches only the mirror.
        owner, name = package.STD_SWIFT_REPO.split("/")
        self.assertIn(f"owner: {owner}\n", workflow)
        self.assertIn(f"repositories: {name}\n", workflow)


class CArchive(unittest.TestCase):
    def test_versions_compat_and_soname(self):
        self.assertEqual(package.compat_version("1.4.2"), "1.0.0")
        self.assertEqual(package.compat_version("0.4.12"), "0.4.0")
        self.assertEqual(package.compat_version("0.0.3"), "0.0.3")
        self.assertEqual(package.compat_version("2.0.0-rc.1"), "2.0.0-rc.1")
        self.assertEqual(package.soname_version("1.2.3+build.5"), "1.2.3")
        self.assertEqual(package.soname_version("2.0.0-rc.1"), "2.0.0-rc.1")
        for version in ("1.0", "01.2.3", "v1.2.3"):
            with self.assertRaises(SystemExit, msg=version):
                package.soname_version(version)

    def test_files_per_platform(self):
        self.assertEqual(package.c_files("moq", "x86_64-unknown-linux-gnu", "0.4.12")["shared"], "lib/libmoq.so.0.4.12")
        self.assertEqual(package.c_files("moq", "aarch64-apple-darwin", "1.0.0")["shared"], "lib/libmoq.1.0.0.dylib")
        windows = package.c_files("moq", "x86_64-pc-windows-msvc", "1.0.0")
        self.assertEqual((windows["static"], windows["shared"], windows["implib"]),
                         ("lib/moq.lib", "bin/moq.dll", "lib/moq.dll.lib"))

    def test_native_libraries_by_platform(self):
        self.assertEqual(package.native_libs("-lgcc_s -lutil -lc", "x86_64-unknown-linux-gnu"),
                         [("lib", "gcc_s"), ("lib", "util"), ("lib", "c")])
        self.assertEqual(package.native_libs("-framework Security -liconv", "aarch64-apple-darwin"),
                         [("framework", "Security"), ("lib", "iconv")])
        self.assertEqual(package.native_libs("kernel32.lib ntdll.lib /defaultlib:msvcrt", "x86_64-pc-windows-msvc"),
                         [("lib", "kernel32"), ("lib", "ntdll"), ("flag", "/defaultlib:msvcrt")])
        for flags, target in (("-Wl,-dead_strip", "aarch64-apple-darwin"), ("-framework Security", "x86_64-unknown-linux-gnu"),
                              ("-lkernel32", "x86_64-pc-windows-msvc")):
            with self.assertRaises(SystemExit, msg=flags):
                package.native_libs(flags, target)

    def test_descriptions(self):
        natives = [("framework", "Security"), ("lib", "iconv")]
        files = package.c_files("moq", "aarch64-apple-darwin", "0.4.12")
        pc = package.pkg_config(info("/src"), natives)
        self.assertIn("Libs: -L${libdir} -lmoq\nLibs.private: -framework Security -liconv\n", pc)
        self.assertIn("Requires: rust2_std >= 1.2.0, rust2_std < 2.0.0\n", pc)
        self.assertIn("Description: Media over QUIC, bindings\n", pc)
        config = package.cmake_config(info("/src"), "aarch64-apple-darwin", files, natives)
        self.assertIn("add_library(moq::moq STATIC IMPORTED)", config)
        self.assertIn("add_library(moq::moq_shared SHARED IMPORTED)", config)
        self.assertIn('IMPORTED_LOCATION "${_moq_prefix}/lib/libmoq.0.4.12.dylib"', config)
        self.assertIn("INTERFACE_LINK_LIBRARIES [==[rust2_std::rust2_std;-framework Security;iconv]==]", config)
        self.assertIn("find_dependency(rust2_std 1.2.0...<2.0.0)", config)
        self.assertIn("INTERFACE_LINK_LIBRARIES rust2_std::rust2_std\n", config)
        self.assertEqual(config.count('INTERFACE_COMPILE_FEATURES "c_std_11;cxx_std_17"'), 2)
        self.assertIn('VERSION_LESS "0.4.0"', package.cmake_version(info("/src")))
        cps = json.loads(package.cps(info("/src"), files, natives))
        self.assertEqual((cps["name"], cps["version"], cps["compat_version"]), ("moq", "0.4.12", "0.4.0"))
        self.assertEqual(cps["default_components"], ["moq"])
        self.assertEqual(cps["requires"], {"rust2_std": {"version": "1.2.0"}})
        self.assertEqual(cps["components"]["moq_shared"]["requires"], ["rust2_std:rust2_std"])
        self.assertEqual(cps["components"]["moq"]["link_libraries"], ["-framework Security", "iconv"])
        self.assertEqual(cps["components"]["moq_shared"]["location"], "@prefix@/lib/libmoq.0.4.12.dylib")
        self.assertEqual(cps["website"], "https://github.com/moq-dev/moq")
        self.assertEqual(cps["version_schema"], "simple")
        prerelease = info("/src", version="2.0.0-rc.1")
        self.assertEqual(json.loads(package.cps(prerelease, files, natives))["version_schema"], "custom")
        self.assertIn("set(PACKAGE_VERSION_COMPATIBLE FALSE)\n", package.cmake_version(prerelease))
        self.assertNotIn("VERSION_LESS", package.cmake_version(prerelease))
        windows = package.cps(info("/src"), package.c_files("moq", "x86_64-pc-windows-msvc", "0.4.12"),
                              [("lib", "ntdll"), ("flag", "/defaultlib:msvcrt")])
        windows = json.loads(windows)["components"]
        self.assertEqual(windows["moq_shared"]["link_location"], "@prefix@/lib/moq.dll.lib")
        self.assertEqual(windows["moq"]["link_flags"], ["/defaultlib:msvcrt"])

    def test_the_older_toolchain_is_a_released_stable_whatever_the_channel(self):
        self.assertEqual(package.older_toolchain("rustc 1.98.1\nhost: x86_64-unknown-linux-gnu\nrelease: 1.98.1\n"), "1.96.0")
        self.assertEqual(package.older_toolchain("release: 1.101.0-beta.3\n"), "1.99.0")
        # A nightly names release 1.N days before 1.(N-2) is out.
        self.assertEqual(package.older_toolchain("release: 1.102.0-nightly\n"), "1.99.0")
        with self.assertRaises(SystemExit):
            package.older_toolchain("release: 2.0.0\n")

    def test_the_minimum_os_is_the_newest_either_load_command_declares(self):
        listing = """libmoq.a(std.o):
Load command 1
      cmd LC_VERSION_MIN_MACOSX
  cmdsize 16
  version 10.12
      sdk n/a
Load command 2
      cmd LC_SOURCE_VERSION
  cmdsize 16
  version 1.2
libmoq.a(moq.o):
Load command 1
      cmd LC_BUILD_VERSION
  cmdsize 24
 platform 1
    minos 10.15
      sdk 26.2
"""
        self.assertEqual(package.declared_os(listing, "libmoq.a"), (10, 15))
        # A source version is no minimum OS.
        with self.assertRaises(SystemExit):
            package.declared_os(listing.split("libmoq.a(moq.o)")[0].replace("LC_VERSION_MIN_MACOSX", "LC_UUID"), "libmoq.a")

    def test_the_c_abi_is_what_every_build_exports_and_the_rest_is_renamed(self):
        listing = """api-0abf9f642fbb3007.api.d0e6e03e8f1aed16-cgu.01.rcgu.o:
api_buf_free T 0 10
api_Batch_drop_signal T 10 10
malloc U

libapi.a[my helper (1).o]:
api_lc_init T 10 10
tty_in C 8 8

libapi.a(std-62cf18f9587165ab.std.c6455289cfba667d-cgu.0.rcgu.o):
rust_eh_personality T 20 10
DW.ref.rust_eh_personality V 0 8
_ZN3std2rt10lang_start17h0123456789abcdefE T 30 10
__cxa_thread_atexit_impl w
"""
        self.assertEqual(package.nm_symbols(listing)[2], ("malloc", "U"))
        self.assertEqual(package.nm_symbols(listing)[3], ("api_lc_init", "T"))
        names = package.defined(listing)
        self.assertEqual(names, {"api_buf_free", "api_Batch_drop_signal", "api_lc_init", "tty_in", "rust_eh_personality",
                                 "DW.ref.rust_eh_personality", "_ZN3std2rt10lang_start17h0123456789abcdefE"})
        with tempfile.TemporaryDirectory() as export:
            # What only a binding's feature builds, such as JNI's, stays out of a static library.
            Path(export, "exports.txt").write_text("# Generated.\nJava_api_1contract kotlin\napi_Batch_drop_signal\n"
                                                   "api_buf_free\napi_ü̈\n", encoding="utf-8")
            self.assertEqual(package.c_abi(export, "x86_64-unknown-linux-gnu"), {"api_Batch_drop_signal", "api_buf_free", "api_ü̈"})
            self.assertEqual(package.c_abi(export, "aarch64-apple-darwin"), {"_api_Batch_drop_signal", "_api_buf_free", "_api_ü̈"})
            Path(export, "exports.txt").write_text("# Generated.\nJava_api_1contract kotlin\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                package.c_abi(export, "x86_64-unknown-linux-gnu")
            # An export an older rust2-ffi wrote has no list.
            Path(export, "exports.txt").unlink()
            with self.assertRaises(SystemExit):
                package.c_abi(export, "x86_64-unknown-linux-gnu")
        new = package.renamed(names - {"api_buf_free", "api_Batch_drop_signal"}, "api", "0123456789abcdef")
        self.assertEqual(new["rust_eh_personality"], "rust_eh_personality.api.0123456789abcdef")
        self.assertEqual(new["_ZN3std2rt10lang_start17h0123456789abcdefE"],
                         "_ZN3std2rt10lang_start17h0123456789abcdefE.api.0123456789abcdef")

    def test_every_section_group_signature_is_found_local_or_not(self):
        groups = """libapi.a(std.o):
COMDAT group section [ 1943] `.group' [DW.ref.rust_eh_personality] contains 2 sections:
   [Index]    Name
   [ 1944]   .data.DW.ref.rust_eh_personality

COMDAT group section [   12] `.group' [_ZN4core3fmt5write17h0123E] contains 1 sections:
"""
        self.assertEqual(package.group_signatures(groups), {"DW.ref.rust_eh_personality", "_ZN4core3fmt5write17h0123E"})

    def test_archive_is_owned_by_no_one(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "moq-ffi-0.4.12-x86_64-unknown-linux-gnu"
            (root / "lib").mkdir(parents=True)
            # Host modes the other way round, which the archive ignores, as Windows reports none.
            (root / "lib/libmoq.so.0.4.12").write_bytes(b"\x7fELF")
            (root / "lib/libmoq.so.0.4.12").chmod(0o600)
            (root / "lib/libmoq.so").symlink_to("libmoq.so.0.4.12")
            (root / "lib/libmoq.a").write_bytes(b"!<arch>\n")
            (root / "lib/libmoq.a").chmod(0o700)
            path = package.pack(root, Path(tmp) / "out.tar.gz", 1_700_000_000, {"lib/libmoq.so.0.4.12"})
            with tarfile.open(path) as archive:
                members = {m.name.split("/", 1)[-1]: m for m in archive.getmembers()}
            self.assertEqual(members["lib/libmoq.so.0.4.12"].mode, 0o755)
            self.assertEqual(members["lib/libmoq.a"].mode, 0o644)
            self.assertEqual(members["lib"].mode, 0o755)
            self.assertEqual((members["lib/libmoq.so"].linkname, members["lib/libmoq.so"].mode), ("libmoq.so.0.4.12", 0o777))
            self.assertEqual({(m.uid, m.uname) for m in members.values()}, {(0, "")})
            self.assertEqual({m.mtime for m in members.values()}, {1_700_000_000})
            with self.assertRaises(SystemExit):
                package.pack(root, Path(tmp) / "out.tar.gz", 1_700_000_000, {"lib/libmoq.so"})

    def test_zip_marks_the_named_library_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "moq-ffi-0.4.12-x86_64-pc-windows-msvc"
            (root / "bin").mkdir(parents=True)
            (root / "bin/moq.dll").write_bytes(b"MZ")
            (root / "bin/moq.dll").chmod(0o600)
            (root / "LICENSE-MIT").write_bytes(b"MIT\n")
            (root / "LICENSE-MIT").chmod(0o700)
            path = package.pack(root, Path(tmp) / "out.zip", 1_700_000_000, {"bin/moq.dll"})
            with zipfile.ZipFile(path) as archive:
                modes = {e.filename.split("/", 1)[1]: e.external_attr >> 16 for e in archive.infolist()}
            self.assertEqual(modes, {"": 0o040755, "bin/": 0o040755, "bin/moq.dll": 0o100755, "LICENSE-MIT": 0o100644})

    def test_archives_are_the_same_bytes_whenever_and_wherever_packed(self):
        with tempfile.TemporaryDirectory() as tmp:
            made = []
            for n, (touch, suffix) in enumerate(((1, ".tar.gz"), (2_000_000_000, ".tar.gz"), (1, ".zip"), (2_000_000_000, ".zip"))):
                base = Path(tmp) / f"base{n}"
                root = base / "moq-ffi-0.4.12-x"
                (root / "lib").mkdir(parents=True)
                for name in ("lib/b.txt", "lib/a.txt", "z.txt"):
                    (root / name).write_text(name)
                    os.utime(root / name, (touch, touch))
                (root / "lib/a.txt").chmod(0o640 if n % 2 else 0o600)
                made.append(package.pack(root, Path(tmp) / f"out{n}{suffix}", 1_700_000_000, {"z.txt"}).read_bytes())
            self.assertEqual(made[0], made[1])
            self.assertEqual(made[2], made[3])


def dart_export(root, version="0.4.12"):
    """The Dart package an export writes, as `dart::pubspec` lays out its pubspec."""
    dart = root / "dart"
    (dart / "lib").mkdir(parents=True)
    (dart / "hook").mkdir()
    (dart / "lib/moq.dart").write_text("library;\n")
    (dart / "hook/build.dart").write_text("void main() {}\n")
    (dart / "pubspec.yaml").write_text(
        "# Generated by rust2-ffi.\nname: moq\ndescription: The pub API of moq-ffi.\n"
        f"version: {version}\n\nenvironment:\n  sdk: ^3.10.0\n")
    return root


def dart_libs(root, facts, skip=()):
    """A library of each Dart target, as `build` names it, its bytes its target."""
    root.mkdir()
    for target in package.DART_TARGETS:
        if target not in skip:
            (root / package.dart_file(facts, target)).write_text(target)
    return root


def dart_privacy(root, found):
    """Each Apple Dart library's privacy manifest, as `build` writes them, from `found`, its
    required-reason APIs by target."""
    root.mkdir()
    for target in (t for t in package.DART_TARGETS if "apple" in t):
        (root / f"{target}.xcprivacy").write_bytes(package.privacy_manifest("moq", found.get(target, {})))
    return root


class PubPackage(unittest.TestCase):
    URL = "https://github.com/moq-dev/moq/releases/download/moq-ffi-v0.4.12/"

    def make(self, facts, libs=None, changes="## API\n\nAdded `moq::Track`.\n", url=URL, privacy=None):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        export = dart_export(tmp / "export")
        (tmp / "changes.md").write_text(changes)
        out = tmp / "pub"
        package.pub_package(facts, export, libs or dart_libs(tmp / "libs", facts), url, tmp / "changes.md",
                            privacy or dart_privacy(tmp / "privacy", {}), out)
        return out

    def test_declares_every_apple_librarys_apis(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        privacy = dart_privacy(tmp / "privacy", {"aarch64-apple-ios": {"FileTimestamp": {"fstat"}},
                                                 "x86_64-apple-darwin": {"SystemBootTime": {"mach_absolute_time"},
                                                                         "FileTimestamp": {"stat"}}})
        with open(self.make(info(tmp), privacy=privacy) / "PrivacyInfo.xcprivacy", "rb") as f:
            declared = package.plistlib.load(f)["NSPrivacyAccessedAPITypes"]
        self.assertEqual(declared, [
            {"NSPrivacyAccessedAPIType": "NSPrivacyAccessedAPICategoryFileTimestamp",
             "NSPrivacyAccessedAPITypeReasons": ["C617.1", "3B52.1"]},
            {"NSPrivacyAccessedAPIType": "NSPrivacyAccessedAPICategorySystemBootTime",
             "NSPrivacyAccessedAPITypeReasons": ["35F9.1"]},
        ])
        # An Apple library's manifest missing fails the package.
        (privacy / "aarch64-apple-ios-sim.xcprivacy").unlink()
        with self.assertRaises(SystemExit):
            self.make(info(tmp), privacy=privacy)

    def test_names_each_library_by_size_hash_and_floor(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        out = self.make(info(tmp))
        release = json.loads((out / "hook/release.json").read_text())
        self.assertEqual(release["url"], self.URL)
        self.assertEqual(set(release["libraries"]), set(package.DART_TARGETS))
        android = release["libraries"]["aarch64-linux-android"]
        self.assertEqual(android, {"file": "moq-ffi-0.4.12-dart-aarch64-linux-android.so", "size": 21,
                                   "sha256": package.hashlib.sha256(b"aarch64-linux-android").hexdigest(),
                                   "minimum": "24"})
        self.assertEqual(release["libraries"]["aarch64-apple-ios-sim"]["file"],
                         "moq-ffi-0.4.12-dart-aarch64-apple-ios-sim.dylib")
        self.assertEqual(release["libraries"]["x86_64-pc-windows-msvc"]["file"], "moq-ffi-0.4.12-dart-x86_64-pc-windows-msvc.dll")
        # Every arm64 Mac runs macOS 11, so no app is too old for its library.
        self.assertNotIn("minimum", release["libraries"]["aarch64-apple-darwin"])
        self.assertEqual(release["libraries"]["x86_64-apple-darwin"]["minimum"], "10.15")
        self.assertTrue((out / "lib/moq.dart").is_file() and (out / "hook/build.dart").is_file())

    def test_states_cargos_facts(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        pubspec = (self.make(info(tmp, homepage="https://moq.dev")) / "pubspec.yaml").read_text()
        self.assertIn('\ndescription: "Media over QUIC, bindings"\nversion: 0.4.12\n'
                      'repository: "https://github.com/moq-dev/moq"\nhomepage: "https://moq.dev"\n\nenvironment:', pubspec)
        # Without Cargo's, the export's own description stays.
        pubspec = (self.make(info(tmp, description=None, repository=None)) / "pubspec.yaml").read_text()
        self.assertIn("\ndescription: The pub API of moq-ffi.\nversion: 0.4.12\n\n", pubspec)

    def test_license_readme_and_changelog(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (tmp / "LICENSE-MIT").write_text("MIT text\n")
        (tmp / "LICENSE-APACHE").write_text("Apache text\n")
        (tmp / "README.md").write_text("# moq\n")
        out = self.make(info(tmp, readme="README.md"))
        self.assertEqual((out / "LICENSE").read_text(), "Apache text\n\nMIT text\n")
        self.assertEqual((out / "README.md").read_text(), "# moq\n")
        self.assertEqual((out / "CHANGELOG.md").read_text(), "## 0.4.12\n\n### API\n\nAdded `moq::Track`.\n")
        bare = Path(self.enterContext(tempfile.TemporaryDirectory()))
        out = self.make(info(bare))
        self.assertEqual((out / "LICENSE").read_text(), "SPDX-License-Identifier: MIT OR Apache-2.0\n")
        self.assertEqual((out / "README.md").read_text(),
                         "# moq\n\nMedia over QUIC, bindings\n\nThe Dart binding of the Rust crate moq-ffi, generated by rust2-ffi.\n")
        with self.assertRaises(SystemExit):
            self.make(info(bare, license=None))

    def test_refuses_a_missing_or_stray_library_and_a_bad_url(self):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        facts = info(tmp)
        with self.assertRaises(SystemExit):
            self.make(facts, libs=dart_libs(tmp / "some", facts, skip={"x86_64-linux-android"}))
        stray = dart_libs(tmp / "stray", facts)
        (stray / "moq-ffi-0.4.11-dart-x86_64-linux-android.so").write_text("old")
        with self.assertRaises(SystemExit):
            self.make(facts, libs=stray)
        with self.assertRaises(SystemExit):
            self.make(facts, url=self.URL.rstrip("/"))
        with self.assertRaises(SystemExit):
            self.make(info(tmp, version="0.4.13"))


class FlutterLog(unittest.TestCase):
    """What the Flutter consumer reads from the device's log, in logcat's brief format."""

    def log(self, *lines):
        log = object.__new__(package.Logcat)
        log.lines, log.pid, log.vm_service = queue.Queue(), None, None
        for line in lines:
            log.lines.put(line)
        log.lines.put(None)
        return log

    def output(self, *lines):
        with mock.patch("sys.stderr"):
            return self.log(*lines).output()

    START = ("--------- beginning of main", "I/flutter ( 4321): engine up", "I/flutter ( 4321): rust2: start")
    LISTENING = "I/flutter ( 4321): The Dart VM service is listening on http://127.0.0.1:37635/Vfh1w_Ak2ZQ=/"

    def test_decodes_the_check_output(self):
        self.assertEqual(self.output(*self.START, "I/flutter ( 4321): rust2: aGk=", "I/flutter ( 4321): rust2: exit 0"), b"hi")

    def test_finds_the_vm_service_before_or_after_the_check(self):
        url = "http://127.0.0.1:37635/Vfh1w_Ak2ZQ=/"
        for lines in ((self.LISTENING, *self.START, "I/flutter ( 4321): rust2: exit 0"),
                      (*self.START, "I/flutter ( 4321): rust2: exit 0", self.LISTENING)):
            with self.subTest(lines), mock.patch("sys.stderr"):
                log = self.log(*lines)
                self.assertEqual(log.output(), b"")
                self.assertEqual(log.listening(), url)

    def test_fails_on_a_crash_before_the_vm_service(self):
        with mock.patch("sys.stderr"), self.assertRaisesRegex(SystemExit, "crashed"):
            log = self.log(*self.START, "I/flutter ( 4321): rust2: exit 0",
                           "F/libc    ( 4321): Fatal signal 6 (SIGABRT), code -6 in tid 4340 (1.ui)")
            log.output()
            log.listening()

    def test_fails_on_the_apps_crash(self):
        for line in ("F/libc    ( 4321): Fatal signal 6 (SIGABRT), code -6 in tid 4340 (1.ui)",
                     "F/DEBUG   (  999): pid: 4321, tid: 4340, name: 1.ui  >>> dev.rust2.consumer <<<",
                     "E/AndroidRuntime( 4321): Process: dev.rust2.consumer, PID: 4321"):
            with self.subTest(line), self.assertRaisesRegex(SystemExit, "crashed"):
                self.output(*self.START, line)

    def test_ignores_another_process_crash(self):
        self.assertEqual(self.output(
            *self.START, "F/libc    (  777): Fatal signal 11 (SIGSEGV)",
            "F/DEBUG   (  999): pid: 777, tid: 777, name: foo  >>> com.android.phone <<<",
            "E/AndroidRuntime(  777): Process: com.android.phone, PID: 777",
            "I/flutter ( 4321): rust2: exit 0"), b"")

    def test_fails_on_a_nonzero_exit(self):
        with self.assertRaisesRegex(SystemExit, "exit 1"):
            self.output(*self.START, "I/flutter ( 4321): rust2: exit 1")


class Sdist(unittest.TestCase):
    def test_moves_each_local_path(self):
        manifest = ('[dependencies]\napi_export = { package = "api", path = "/src/api", features = ["x"] }\n'
                    'serde = "1"\n[target."cfg(unix)".dependencies]\ntls = { path = "/src/tls" }\n'
                    '[patch.crates-io.url]\npath = "/vendor/url"\n')
        moves = {"/src/api": "../sources/src/api", "/src/tls": "../sources/src/tls", "/vendor/url": "../sources/vendor/url"}
        moved = tomllib.loads(package.relocate(manifest, moves, strict=True))
        self.assertEqual(moved["dependencies"]["api_export"], {"package": "api", "path": "../sources/src/api", "features": ["x"]})
        self.assertEqual(moved["target"]["cfg(unix)"]["dependencies"]["tls"]["path"], "../sources/src/tls")
        self.assertEqual(moved["patch"]["crates-io"]["url"]["path"], "../sources/vendor/url")

    def test_moves_each_path_once(self):
        # One package's new path is another's old one, as relative keys can make: each path
        # moves by its original value alone.
        manifest = '[dependencies]\na = { path = "../a" }\nb = { path = "../sources/a" }\n'
        moves = {"../a": "../sources/a", "../sources/a": "../sources/sources/a"}
        moved = tomllib.loads(package.relocate(manifest, moves, strict=True))
        self.assertEqual(moved["dependencies"], {"a": {"path": "../sources/a"}, "b": {"path": "../sources/sources/a"}})

    def test_refuses_a_path_no_package_lies_at(self):
        manifest = '[dependencies]\na = { path = "/src/a" }\nb = { path = "/elsewhere/b" }\n'
        with self.assertRaises(SystemExit):
            package.relocate(manifest, {"/src/a": "../sources/a"}, strict=True)
        # A package's own manifest may name what its build never loads, such as a dev-dependency.
        moved = tomllib.loads(package.relocate(manifest, {"/src/a": "../a"}))
        self.assertEqual(moved["dependencies"], {"a": {"path": "../a"}, "b": {"path": "/elsewhere/b"}})

    def test_a_dependency_named_path_is_searched(self):
        manifest = ('[dependencies]\npath = { package = "helper", path = "/src/helper" }\n'
                    '[target.x.dependencies]\nb = { path = "../b" }\n')
        self.assertEqual(package.manifest_paths(tomllib.loads(manifest)), ["/src/helper", "../b"])
        moved = tomllib.loads(package.relocate(manifest, {"/src/helper": "../helper", "../b": "../b"}, strict=True))
        self.assertEqual(moved["dependencies"]["path"], {"package": "helper", "path": "../helper"})

    def test_refuses_a_path_spelled_otherwise(self):
        with self.assertRaises(SystemExit):
            package.relocate("[dependencies]\na = { path = '/src/a' }\n", {"/src/a": "../a"})

    def test_a_root_package_keeps_its_workspace_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "Cargo.toml"
            root.write_text('cargo-features = ["edition2027"]\n[package]\nname = "root"\n[dependencies]\nx = "1"\n'
                            '[workspace]\nmembers = ["fixtures/*"]\n[workspace.package]\nversion = "0.4.12"\n'
                            '[workspace.dependencies]\nkio = { path = "rs/kio", features = ["runtime"] }\n'
                            '[workspace.lints.clippy]\nall = { level = "warn", priority = -1 }\n'
                            'quoted = "a \\"b\\" \\u00e9"\n[profile.release]\nlto = true\n')
            reduced = tomllib.loads(package.workspace_manifest(root))
        self.assertEqual(set(reduced), {"cargo-features", "workspace"})
        self.assertEqual(reduced["workspace"]["dependencies"]["kio"], {"path": "rs/kio", "features": ["runtime"]})
        self.assertEqual(reduced["workspace"]["lints"]["clippy"]["all"], {"level": "warn", "priority": -1})
        self.assertEqual(reduced["workspace"]["lints"]["clippy"]["quoted"], 'a "b" \u00e9')

    def test_moves_a_reduced_roots_absolute_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "Cargo.toml"
            root.write_text('[workspace]\nmembers = ["rs/*"]\n[workspace.dependencies]\n'
                            'kio = { path = "/src/kio", "odd key" = 1 }\n')
            moved = package.relocate(package.workspace_manifest(root), {"/src/kio": "kio"})
        self.assertEqual(tomllib.loads(moved)["workspace"]["dependencies"]["kio"], {"path": "kio", "odd key": 1})

    def test_pins_the_channel_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            crate = root / "rs" / "moq-ffi"
            crate.mkdir(parents=True)
            self.assertIsNone(package.toolchain(crate))
            (root / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.98.1"\ncomponents = ["clippy"]\n')
            self.assertEqual(tomllib.loads(package.toolchain(crate)),
                             {"toolchain": {"channel": "1.98.1", "profile": "minimal"}})
            # The legacy file, nearer, wins, as rustup reads it.
            (crate / "rust-toolchain").write_text("nightly-2026-11-12\n")
            self.assertEqual(tomllib.loads(package.toolchain(crate))["toolchain"]["channel"], "nightly-2026-11-12")
            (crate / "rust-toolchain").write_text('[toolchain]\npath = "/opt/rust"\n')
            with self.assertRaises(SystemExit):
                package.toolchain(crate)

    def test_builds_on_every_target_it_stages(self):
        targets = tomllib.loads(package.pyproject(["x86_64-unknown-linux-musl"]))
        self.assertEqual(targets["build-system"], {"requires": [], "build-backend": "backend", "backend-path": ["rust2"]})
        self.assertEqual(targets["tool"]["rust2-ffi"]["targets"], ["x86_64-unknown-linux-musl"])
        # The builder stages each sdist target's API on some host.
        workflow = (package.ROOT / ".github" / "workflows" / "bindings.yml").read_text(encoding="utf-8")
        for target in package.SDIST_TARGETS:
            self.assertRegex(workflow, rf"\n            targets: .*\b{target}\b")

    def test_archive_and_its_rebuild(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # A path may hold any line break but LF, which ends each record of rust2/executables.
            files = {"PKG-INFO": (b"Metadata-Version: 2.4\nName: moq-ffi\nVersion: 0.4.12rc1\n\n", False),
                     "sources/kio/configure": (b"#!/bin/sh\n", True), "binding/Cargo.toml": (b"[package]\n", False),
                     "sources/kio/odd\u2028\x85name.sh": (b"#!/bin/sh\n", True)}
            path = backend.write_sdist(root, "moq-ffi", "0.4.12rc1", files, 1700000000)
            self.assertEqual(path.name, "moq_ffi-0.4.12rc1.tar.gz")
            with tarfile.open(path) as tar:
                members = tar.getmembers()
                self.assertEqual([m.name for m in members],
                                 [f"moq_ffi-0.4.12rc1/{n}" for n in sorted([*files, "rust2/executables"])])
                self.assertEqual({m.name.split("/", 1)[1]: (m.mode, m.mtime) for m in members},
                                 {"PKG-INFO": (0o644, 1700000000), "binding/Cargo.toml": (0o644, 1700000000),
                                  "rust2/executables": (0o644, 1700000000), "sources/kio/configure": (0o755, 1700000000),
                                  "sources/kio/odd\u2028\x85name.sh": (0o755, 1700000000)})
                self.assertEqual(tar.extractfile("moq_ffi-0.4.12rc1/rust2/executables").read(),
                                 "sources/kio/configure\nsources/kio/odd\u2028\x85name.sh\n".encode())
                tar.extractall(root / "tree", filter="data")
            tree = root / "tree" / "moq_ffi-0.4.12rc1"
            # Modes the other way round, as a Windows extraction can leave them: the rebuild
            # reads the list instead.
            (tree / "sources" / "kio" / "configure").chmod(0o644)
            (tree / "sources" / "kio" / "odd\u2028\x85name.sh").chmod(0o644)
            (tree / "PKG-INFO").chmod(0o755)
            # What a build wrote is no source.
            (tree / "binding" / "target" / "release").mkdir(parents=True)
            (tree / "binding" / "target" / "release" / "libmoq.so").write_bytes(b"\x7fELF")
            (tree / "rust2" / "__pycache__").mkdir(parents=True)
            (tree / "rust2" / "__pycache__" / "backend.pyc").write_bytes(b"")
            (tree / "dist").mkdir()
            (tree / "dist" / "moq_ffi-0.4.12rc1.tar.gz").write_bytes(path.read_bytes())
            with mock.patch.object(Path, "cwd", return_value=tree), mock.patch.dict(os.environ, clear=True):
                (tree / "dist" / backend.build_sdist(tree / "dist")).replace(root / "again.tar.gz")
            # The same bytes, stamped with the time the sdist's files carry.
            self.assertEqual((root / "again.tar.gz").read_bytes(), path.read_bytes())
            # A list naming what the sdist lacks is no sdist of ours.
            (tree / "rust2" / "executables").write_text("sources/kio/gone\n")
            with mock.patch.object(Path, "cwd", return_value=tree), self.assertRaises(SystemExit):
                backend.build_sdist(tree / "dist")
            with self.assertRaises(SystemExit):
                backend.write_sdist(root, "moq-ffi", "0.4.12rc1", {"rust2/executables": (b"", False)}, 1700000000)

    def test_records_end_at_lf_alone(self):
        self.assertEqual(backend.lines("a\u2028b\x85c\rd\n\ne\n", "list"), ["a\u2028b\x85c\rd", "", "e"])
        self.assertEqual(backend.lines("", "list"), [])
        with self.assertRaises(SystemExit):
            backend.lines("a\nb", "list")

    def test_executables_from_gits_index(self):
        # What a Windows checkout keeps of an exec bit, which its file system drops: a link's
        # is its target's, as a Unix file system reads it.
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            git = ["git", "-C", repo, "-c", "core.symlinks=true"]
            subprocess.run(["git", "init", "-q", repo], check=True)
            crate = repo / "crates" / "kio"
            (crate / "src").mkdir(parents=True)
            (repo / "tools").mkdir()
            for name in ("crates/kio/configure", "crates/kio/src/lib.rs", "tools/run.sh", "tools/data.txt"):
                (repo / name).write_bytes(b"#!/bin/sh\n")
            (crate / "run.sh").symlink_to("../../tools/run.sh")
            (crate / "tools").symlink_to("../../tools", target_is_directory=True)
            (Path(tmp) / "elsewhere.sh").write_bytes(b"#!/bin/sh\n")
            (crate / "elsewhere.sh").symlink_to(Path(tmp) / "elsewhere.sh")
            subprocess.run([*git, "add", "."], check=True)
            subprocess.run([*git, "update-index", "--chmod=+x", "crates/kio/configure", "tools/run.sh"], check=True)
            # A link Git tracks that a checkout without core.symlinks holds as a file of its target's name.
            blob = subprocess.run([*git, "hash-object", "-w", "--stdin"], input=b"../../tools/run.sh", capture_output=True,
                                  check=True).stdout.decode().strip()
            (crate / "flat.sh").write_bytes(b"../../tools/run.sh")
            subprocess.run([*git, "update-index", "--add", "--cacheinfo", f"120000,{blob},crates/kio/flat.sh"], check=True)
            index = package.git_index(crate)
            self.assertEqual(index[0], Path(os.path.realpath(repo)))
            for name, executable in [("configure", True), ("src/lib.rs", False), ("run.sh", True), ("tools/run.sh", True),
                                     ("tools/data.txt", False)]:
                self.assertEqual(package.git_executable(crate, name, index), executable, name)
            for name in ("flat.sh", "elsewhere.sh"):
                with self.assertRaises(SystemExit):
                    package.git_executable(crate, name, index)
        # A path dependency unpacked from an archive, outside any work tree.
        with tempfile.TemporaryDirectory() as outside:
            self.assertIsNone(package.git_index(outside))


class Backend(unittest.TestCase):
    def test_macos_tags_as_pip_reads_them(self):
        with mock.patch.object(backend.sys, "platform", "darwin"):
            for target, asked, built, tag in [("aarch64-apple-darwin", None, "11.0", "macosx_11_0_arm64"),
                                              ("x86_64-apple-darwin", None, "10.12", "macosx_10_12_x86_64"),
                                              ("x86_64-apple-darwin", "10.15", "10.15", "macosx_10_15_x86_64"),
                                              ("aarch64-apple-darwin", "14.2", "14.2", "macosx_14_0_arm64"),
                                              # Older than the target's oldest, which rustc builds for instead.
                                              ("x86_64-apple-darwin", "10.9", "10.12", "macosx_10_12_x86_64"),
                                              ("aarch64-apple-darwin", "10.15", "11.0", "macosx_11_0_arm64")]:
                env = {} if asked is None else {"MACOSX_DEPLOYMENT_TARGET": asked}
                self.assertEqual(backend.platform_tag(target, env), tag)
                # cargo builds for the floor the tag claims.
                self.assertEqual(env["MACOSX_DEPLOYMENT_TARGET"], built)
            with self.assertRaises(SystemExit):
                backend.platform_tag("aarch64-apple-darwin", {"MACOSX_DEPLOYMENT_TARGET": "sonoma"})

    def test_musl_links_its_c_runtime_dynamically(self):
        flag = "-Ctarget-feature=-crt-static"
        self.assertEqual(backend.dynamic_crt("x86_64-unknown-linux-gnu", {}), [])
        self.assertEqual(backend.dynamic_crt("x86_64-unknown-linux-musl", {}),
                         ["--config", f'target.x86_64-unknown-linux-musl.rustflags = ["{flag}"]'])
        # Either variable, even empty, is all cargo reads, so the flag joins it.
        for name, value, want in [("RUSTFLAGS", "", flag), ("RUSTFLAGS", "-Copt-level=2", f"-Copt-level=2 {flag}"),
                                  ("CARGO_ENCODED_RUSTFLAGS", "-Copt-level=2", f"-Copt-level=2\x1f{flag}")]:
            env = {name: value}
            self.assertEqual(backend.dynamic_crt("aarch64-unknown-linux-musl", env), [])
            self.assertEqual(env[name], want)

    def test_foreign_sdist_targets_stop_before_cargo(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (root / "PKG-INFO").write_text("Name: auditcheck\nVersion: 0.1.0\n")
        (root / "binding").mkdir()
        (root / "binding/Cargo.toml").write_text('[lib]\nname = "auditcheck"\n'
                                                '[features]\npython = ["pyo3-ffi/abi3-py310"]\n')
        for system, platform_tag, machine, width, host, native, foreign in [
            ("linux", "linux-x86_64", "x86_64", 8, "x86_64-pc-linux-gnu", "x86_64-unknown-linux-gnu",
             ["x86_64-pc-windows-msvc", "x86_64-linux-android", "wasm32-wasip1", "x86_64-unknown-linux-musl",
              "aarch64-unknown-linux-gnu", "i686-unknown-linux-gnu", "x86_64-unknown-linux-gnux32"]),
            ("linux", "linux-x86_64", "x86_64", 4, "i686-pc-linux-gnu", "i686-unknown-linux-gnu",
             ["x86_64-unknown-linux-gnu"]),
            ("linux", "linux-aarch64", "aarch64", 8, "aarch64-alpine-linux-musl", "aarch64-unknown-linux-musl",
             ["aarch64-unknown-linux-gnu", "aarch64-linux-android"]),
            ("linux", "linux-aarch64", "aarch64", 4, "arm-linux-gnueabihf", "armv7-unknown-linux-gnueabihf",
             ["aarch64-unknown-linux-gnu"]),
            ("darwin", "macosx-10.15-universal2", "x86_64", 8, None, "x86_64-apple-darwin",
             ["aarch64-apple-darwin", "x86_64-apple-ios", "x86_64-apple-ios-macabi"]),
            ("win32", "win-arm64", "ARM64", 8, None, "aarch64-pc-windows-msvc", ["x86_64-pc-windows-msvc"]),
            ("win32", "win32", "AMD64", 4, None, "i686-pc-windows-msvc", ["x86_64-pc-windows-msvc"]),
            ("win32", "mingw_x86_64_ucrt_gnu", "AMD64", 8, None, "x86_64-pc-windows-gnu",
             ["x86_64-pc-windows-msvc", "i686-pc-windows-gnu"]),
            ("win32", "mingw_x86_64_clang", "AMD64", 8, None, "x86_64-pc-windows-gnullvm",
             ["x86_64-pc-windows-msvc", "i686-pc-windows-gnu"]),
            ("win32", "mingw_aarch64_ucrt_llvm", "ARM64", 8, None, "aarch64-pc-windows-gnullvm",
             ["aarch64-pc-windows-msvc", "x86_64-pc-windows-gnu"]),
            ("win32", "mingw_i686", "AMD64", 4, None, "i686-pc-windows-gnu", ["x86_64-pc-windows-gnu"]),
        ]:
            (root / "pyproject.toml").write_text(package.pyproject([native, *foreign]))
            with self.subTest(platform=platform_tag, width=width), \
                    mock.patch.object(Path, "cwd", return_value=root), \
                    mock.patch.object(backend.sys, "platform", system), \
                    mock.patch.object(backend.platform, "machine", return_value=machine), \
                    mock.patch.object(backend.struct, "calcsize", return_value=width), \
                    mock.patch.object(backend.sysconfig, "get_platform", return_value=platform_tag), \
                    mock.patch.object(backend.sysconfig, "get_config_var", side_effect={"HOST_GNU_TYPE": host}.get), \
                    mock.patch.object(backend.subprocess, "run",
                                      return_value=subprocess.CompletedProcess([], 20)) as run:
                for target in foreign:
                    with self.subTest(target=target), mock.patch.dict(os.environ, CARGO_BUILD_TARGET=target,
                                                                    clear=True):
                        with self.assertRaisesRegex(SystemExit, fr"{target} .*this Python"):
                            backend.build_wheel(root)
                        self.assertEqual(run.call_count, 0)
                with mock.patch.dict(os.environ, CARGO_BUILD_TARGET=native, clear=True):
                    with self.assertRaisesRegex(SystemExit, "cargo failed with status 20"):
                        backend.build_wheel(root)
                run.assert_called_once()
                command = run.call_args.args[0]
                self.assertEqual(command[:2], ["cargo", "rustc"])
                self.assertEqual(command[command.index("--target") + 1], native)


class Template(unittest.TestCase):
    def test_fills_every_identity(self):
        text = package.template(info("/src"), "rs/moq-ffi/Cargo.toml", "a" * 40, "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi")
        self.assertIn("uses: *builder\n", text)
        self.assertIn("BUILDER: &builder kixel-ai/rust2/.github/workflows/bindings.yml@" + "a" * 40 + "\n", text)
        self.assertIn(f"ROOT: {package.RELEASE_ROOT}\n", text)
        self.assertIn('- "moq-ffi-v*"', text)
        self.assertIn("url: https://pypi.org/p/moq-ffi", text)
        self.assertIn("owner: moq-dev\n", text)
        self.assertIn("repositories: moq-swift-ffi\n", text)
        self.assertIn("go-module: moq.dev/moq-ffi\n", text)
        self.assertIn("tag: ${{ github.ref_type == 'tag' && github.ref_name || '' }}\n", text)
        self.assertIn("name: moq-ffi-pub\n", text)
        self.assertIn('"$XCFRAMEWORK" release/api.json dist/c/* dist/dart/*', text)
        self.assertNotRegex(text, r"@[A-Z_]+@")

    def test_refuses_a_movable_pin_or_bad_mirror(self):
        with self.assertRaises(SystemExit):
            package.template(info("/src"), "Cargo.toml", "main", "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi")
        with self.assertRaises(SystemExit):
            package.template(info("/src"), "Cargo.toml", "a" * 40, "moq-swift-ffi", "moq.dev/moq-ffi")
        for module in ["moq", "moq.dev/moq-ffi/", "moq.dev/moq-ffi/v2"]:
            with self.assertRaises(SystemExit):
                package.template(info("/src"), "Cargo.toml", "a" * 40, "moq-dev/moq-swift-ffi", module)

    def test_web_lines_follow_the_scope(self):
        shipped = package.template(info("/src"), "rs/moq-ffi/Cargo.toml", "a" * 40, "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi", "moq")
        self.assertIn("\n      web-manifest-path: rs/moq-ffi/Cargo.toml\n      scope: moq\n", shipped)
        self.assertIn("@moq/moq-ffi on npm and JSR, and the React Native package, @moq/moq-ffi-rn on npm", shipped)
        none = package.template(info("/src"), "rs/moq-ffi/Cargo.toml", "a" * 40, "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi")
        self.assertIn("      # web-manifest-path: rs/moq-ffi/Cargo.toml\n", none)
        self.assertNotIn("\n      web-manifest-path:", none)
        self.assertNotRegex(none, r"@[A-Z_]+@")

    def test_maven_lines_follow_the_group(self):
        args = (info("/src"), "rs/moq-ffi/Cargo.toml", "a" * 40, "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi")
        shipped = package.template(*args, group="dev.moq")
        self.assertIn("\n      maven-group: dev.moq\n", shipped)
        self.assertIn("dev.moq:moq-ffi on Maven Central", shipped)
        self.assertIn("name: moq-ffi-maven", shipped)
        none = package.template(*args)
        self.assertIn("      # maven-group: <group>\n", none)
        self.assertNotIn("\n      maven-group:", none)
        self.assertNotRegex(none, r"@[A-Z_]+@")
        for group in ["moq", "dev.moq/", "dev..moq"]:
            with self.assertRaises(SystemExit):
                package.template(*args, group=group)


class Maven(unittest.TestCase):
    def fields(self, **overrides):
        text = package.pom(info("/src", **overrides), "dev.moq", "1.10.2")
        root = xml.etree.ElementTree.fromstring(text)
        ns = {"m": "http://maven.apache.org/POM/4.0.0"}
        return root, ns

    def test_pom_states_what_central_requires(self):
        root, ns = self.fields(authors=["Luke Curley <kixelated@gmail.com>", "Someone"])
        get = lambda path: [e.text for e in root.findall(path, ns)]  # noqa: E731
        self.assertEqual(get("m:groupId") + get("m:artifactId") + get("m:version") + get("m:packaging"),
                         ["dev.moq", "moq-ffi", "0.4.12", "jar"])
        # Gradle reads the .module, which gives Android the AAR, only when the POM says it has one.
        self.assertIn("<!-- do_not_remove: published-with-gradle-metadata -->", package.pom(info("/src"), "dev.moq", "1.10.2"))
        self.assertEqual(get("m:description"), ["Media over QUIC, bindings"])
        # No homepage: the repository is the project's URL.
        self.assertEqual(get("m:url"), ["https://github.com/moq-dev/moq"])
        # Each alternative of an OR, any of which a user may choose, as Maven reads several.
        self.assertEqual(get("m:licenses/m:license/m:name"), ["MIT", "Apache-2.0"])
        self.assertEqual(get("m:licenses/m:license/m:url"),
                         ["https://spdx.org/licenses/MIT.html", "https://spdx.org/licenses/Apache-2.0.html"])
        self.assertEqual(get("m:developers/m:developer/m:name"), ["Luke Curley", "Someone"])
        self.assertEqual(get("m:developers/m:developer/m:email"), ["kixelated@gmail.com"])
        self.assertEqual(get("m:scm/m:connection"), ["scm:git:https://github.com/moq-dev/moq.git"])
        # XZ for Java at run time only, which Maven resolves on the JVM alone, as it reads no .module,
        # and rust2-std's Kotlin types from this checkout's version to its ABI's next.
        low, high = package.std_requirement(package.std_version("kotlin"))
        self.assertEqual(get("m:dependencies/m:dependency/m:artifactId"),
                         ["kotlin-stdlib", "kotlinx-coroutines-core", "rust2-std", "xz"])
        self.assertEqual(get("m:dependencies/m:dependency/m:groupId")[2], "ai.kixel")
        self.assertEqual(get("m:dependencies/m:dependency/m:version"),
                         [f"{package.KOTLIN_API}.0", "1.10.2", f"[{low},{high})", package.XZ_JAVA[2]])
        self.assertEqual(get("m:dependencies/m:dependency/m:scope"), ["compile", "compile", "compile", "runtime"])

    def test_pom_derives_or_refuses_the_rest(self):
        # No authors: the repository's owner, who publishes it.
        root, ns = self.fields()
        self.assertEqual([e.text for e in root.findall("m:developers/m:developer/m:url", ns)], ["https://github.com/moq-dev"])
        # An expression more than a choice is one license, with no single URL.
        root, ns = self.fields(license="MIT AND (Apache-2.0 OR BSD-3-Clause)")
        self.assertEqual([e.text for e in root.findall("m:licenses/m:license/m:name", ns)], ["MIT AND (Apache-2.0 OR BSD-3-Clause)"])
        self.assertEqual(root.findall("m:licenses/m:license/m:url", ns), [])
        # Text is escaped.
        root, ns = self.fields(description="a <b> & c")
        self.assertEqual(root.find("m:description", ns).text, "a <b> & c")
        for missing in ({"description": None}, {"repository": None}, {"license": None}, {"license": "MIT/Apache-2.0"},
                        {"version": "1.0.0+build"}):
            with self.assertRaises(SystemExit, msg=missing):
                package.pom(info("/src", **missing), "dev.moq", "1.10.2")

    def test_module_gives_android_the_aar_and_the_jvm_the_jar(self):
        files = {f"moq-ffi-0.4.12{suffix}": suffix.encode() for suffix in (".jar", ".aar", "-sources.jar", "-javadoc.jar")}
        module = json.loads(package.gradle_module("dev.moq", "moq-ffi", "0.4.12", package.maven_dependencies("1.10.2"), files))
        self.assertEqual(module["component"], {"group": "dev.moq", "module": "moq-ffi", "version": "0.4.12",
                                               "attributes": {"org.gradle.status": "release"}})
        attribute = lambda v, *names: next(v["attributes"][n] for n in names if n in v["attributes"])  # noqa: E731
        chosen = {(attribute(v, "org.gradle.jvm.environment", "org.gradle.docstype"), v["attributes"]["org.gradle.usage"]):
                  v["files"][0]["name"] for v in module["variants"]}
        self.assertEqual(chosen, {("android", "java-api"): "moq-ffi-0.4.12.aar", ("android", "java-runtime"): "moq-ffi-0.4.12.aar",
                                  ("standard-jvm", "java-api"): "moq-ffi-0.4.12.jar", ("standard-jvm", "java-runtime"): "moq-ffi-0.4.12.jar",
                                  ("sources", "java-runtime"): "moq-ffi-0.4.12-sources.jar",
                                  ("javadoc", "java-runtime"): "moq-ffi-0.4.12-javadoc.jar"})
        jar = next(v for v in module["variants"] if v["name"] == "jvmRuntimeElements")
        self.assertEqual(jar["files"][0]["size"], 4)
        self.assertEqual(jar["files"][0]["sha256"], package.hashlib.sha256(b".jar").hexdigest())
        # XZ for Java decompresses the jar's libraries on the JVM, so Android, whose AAR's are
        # uncompressed, and compiling against the jar never pull it.
        modules = {v["name"]: [d["module"] for d in v.get("dependencies", [])] for v in module["variants"]}
        self.assertEqual(modules["jvmRuntimeElements"], ["kotlin-stdlib", "kotlinx-coroutines-core", "rust2-std", "xz"])
        for variant in ("jvmApiElements", "androidApiElements", "androidRuntimeElements"):
            self.assertEqual(modules[variant], ["kotlin-stdlib", "kotlinx-coroutines-core", "rust2-std"], variant)
        low, high = package.std_requirement(package.std_version("kotlin"))
        std = next(d for d in jar["dependencies"] if d["module"] == "rust2-std")
        self.assertEqual(std, {"group": "ai.kixel", "module": "rust2-std", "version": {"strictly": f"[{low},{high})"}})
        self.assertEqual(jar["attributes"]["org.jetbrains.kotlin.platform.type"], "jvm")

    def test_android_symbols_zip_holds_each_abi_as_play_takes_it(self):
        with tempfile.TemporaryDirectory() as tmp:
            libs = Path(tmp)
            for abi in package.ANDROID_TARGETS.values():
                (libs / "android-symbols" / abi).mkdir(parents=True)
                (libs / "android-symbols" / abi / "libmoq.so").write_bytes(abi.encode())
            self.assertEqual(package.android_symbols_name(info("/src")), "moq-ffi-0.4.12-android-symbols.zip")
            entries = package.android_symbols_entries(libs, "moq")
            self.assertEqual([(n, d) for n, d, _ in entries], [("arm64-v8a/libmoq.so", b"arm64-v8a"),
                                                               ("armeabi-v7a/libmoq.so", b"armeabi-v7a"),
                                                               ("x86_64/libmoq.so", b"x86_64")])
            # A ZIP lacking one of the AAR's libraries fails before any tool reads it.
            path = libs / "symbols.zip"
            package.write_zip(path, entries[:2], 1700000000)
            aar = {f"jni/{n}": d for n, d, _ in entries}
            with self.assertRaisesRegex(SystemExit, "not the AAR's libraries"):
                package.symbolicates(aar, path)

    def test_prerelease_orders_before_its_release(self):
        self.assertEqual(package.maven_version("1.0.0-rc.1"), "1.0.0-rc.1")
        with self.assertRaises(SystemExit):
            package.maven_version("1.0.0-dev")


def web_export(root, version="0.4.12"):
    """The parts of an export's web/ directory a web package reads."""
    web = root / "web"
    web.mkdir(parents=True)
    for stem in ("index", "rt", "glue", "Session"):
        (web / f"{stem}.ts").write_text(f'// {stem}\nimport * as std from "@rust2/std";\n')
        (web / f"{stem}.js").write_text(f"// {stem}\n")
        (web / f"{stem}.d.ts").write_text(f"// {stem}\n")
    manifest = {"name": "moq-ffi", "version": version, "description": "generated", "type": "module",
                "sideEffects": False, "exports": {".": {"types": "./index.d.ts", "default": "./index.js"}},
                "peerDependencies": {"@rust2/std": "^0.1.1"}, "files": ["*.js", "*.d.ts", "moq.wasm"]}
    (web / "package.json").write_text(package.json.dumps(manifest))
    (root / "moq.wasm").write_bytes(b"\0asm\1\0\0\0")
    return web


class Web(unittest.TestCase):
    def test_npm_and_jsr_layouts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "LICENSE-MIT").write_text("MIT\n")
            web = web_export(root / "export")
            npm, jsr = package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out")
            self.assertEqual(sorted(p.name for p in npm.iterdir()), [
                "LICENSE-MIT", "Session.d.ts", "Session.js", "glue.d.ts", "glue.js", "index.d.ts", "index.js",
                "moq.wasm", "package.json", "rt.d.ts", "rt.js"])
            self.assertEqual(sorted(p.name for p in jsr.iterdir()), [
                "LICENSE-MIT", "Session.ts", "glue.ts", "index.ts", "jsr.json", "moq.wasm", "rt.ts"])
            manifest = package.json.loads((npm / "package.json").read_text())
            self.assertEqual(list(manifest)[:6], ["name", "version", "description", "license", "repository", "type"])
            self.assertEqual(manifest["name"], "@moq/moq-ffi")
            self.assertEqual(manifest["description"], "Media over QUIC, bindings")
            self.assertEqual(manifest["repository"], {"type": "git", "url": "git+https://github.com/moq-dev/moq"})
            self.assertEqual(manifest["exports"]["."]["types"], "./index.d.ts")
            self.assertIn("LICENSE-MIT", manifest["files"])
            self.assertEqual(manifest["peerDependencies"], {"@rust2/std": "^0.1.1"})
            self.assertNotIn("dependencies", manifest)
            config = package.json.loads((jsr / "jsr.json").read_text())
            self.assertEqual(config["name"], "@moq/moq-ffi")
            self.assertEqual(config["exports"], {".": "./index.ts", "./Session": "./Session.ts", "./glue": "./glue.ts", "./rt": "./rt.ts"})
            # JSR's modules import `@rust2/std` from npm, by the range npm's takes as a peer.
            self.assertEqual((jsr / "rt.ts").read_text(), '// rt\nimport * as std from "npm:@rust2/std@^0.1.1";\n')

    def test_refuses_a_dependency_besides_std(self):
        for field, change, refusal in [
            ("peerDependencies", {"left-pad": "^0.1.1"}, "not @rust2/std alone"),
            ("dependencies", {"@rust2/std": "^0.1.1"}, "has peers alone"),
        ]:
            with self.subTest(field), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                web = web_export(root / "export")
                manifest = package.json.loads((web / "package.json").read_text())
                manifest.setdefault(field, {}).update(change)
                (web / "package.json").write_text(package.json.dumps(manifest))
                with self.assertRaisesRegex(SystemExit, refusal):
                    package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out")

    def test_only_jsr_wasm_loses_the_name_section(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            web = web_export(root / "export")
            wasm = root / "export/moq.wasm"
            # An empty type vector, a module name, and another custom section with a
            # multibyte length whose name starts with the same four bytes.
            core = wasm.read_bytes() + b"\1\1\0"
            names = b"\0\11\4name\0\2\1m"
            other = b"\0\x80\1\10name-ext" + b"x" * 119
            wasm.write_bytes(core + names + other)
            npm, jsr = package.web_package(info(root), web, wasm, "moq", root / "out")
            self.assertEqual((npm / "moq.wasm").read_bytes(), core + names + other)
            self.assertEqual((jsr / "moq.wasm").read_bytes(), core + other)
            self.assertEqual(wasm.read_bytes(), core + names + other)

    def test_refuses_truncated_wasm_section(self):
        with tempfile.TemporaryDirectory() as tmp:
            wasm = Path(tmp) / "moq.wasm"
            wasm.write_bytes(b"\0asm\1\0\0\0\0\1\4")
            with self.assertRaisesRegex(SystemExit, "truncated WebAssembly custom section name at byte 11"):
                package.wasm_without_names(wasm)

    def test_names_a_lone_license_file_for_jsr(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "terms.txt").write_text("Terms\n")
            web = web_export(root / "export")
            unlicensed = info(root, license=None, license_file="terms.txt")
            npm, jsr = package.web_package(unlicensed, web, root / "export/moq.wasm", "moq", root / "out")
            self.assertTrue((npm / "terms.txt").is_file())
            self.assertEqual((jsr / "LICENSE").read_text(), "Terms\n")
            self.assertFalse((jsr / "terms.txt").exists())
            (root / "terms.txt").unlink()
            with self.assertRaises(SystemExit):
                package.web_package(info(root, license=None), web, root / "export/moq.wasm", "moq", root / "out")

    def test_size_unless_the_crate_chooses(self):
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "Cargo.toml"
            manifest.write_text('[profile.release]\nlto = "fat"\n')
            self.assertEqual(package.web_profile(manifest), {"CARGO_PROFILE_RELEASE_OPT_LEVEL": "s"})
            manifest.write_text('[profile.release]\nopt-level = 3\n')
            self.assertEqual(package.web_profile(manifest), {})

    def test_drops_an_earlier_tarball(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            web = web_export(root / "export")
            (root / "out").mkdir()
            (root / "out/moq-moq-ffi-0.4.11.tgz").write_bytes(b"old")
            package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out")
            self.assertEqual(list((root / "out").glob("*.tgz")), [])

    def test_refuses_another_version(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            web = web_export(root / "export", version="0.0.1")
            with self.assertRaises(SystemExit):
                package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out")

    def test_names_jsr_can_spell(self):
        self.assertEqual(package.package_name(info("/src"), "moq"), "@moq/moq-ffi")
        for scope in ("Moq", "-moq", "moq_dev", "m"):
            with self.assertRaises(SystemExit):
                package.package_name(info("/src"), scope)
        with self.assertRaises(SystemExit):
            package.package_name(info("/src", name="moq_ffi"), "moq")

    def test_check_imports_the_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            check = Path(tmp) / "check.ts"
            check.write_text('import * as api from "./web/index.ts";\nimport type * as rt from "./web/rt.ts";\n'
                             "import * as Error_ from './web/Error_.ts';\n")
            self.assertEqual(package.check_program(check, "@moq/moq-ffi"),
                             'import * as api from "@moq/moq-ffi";\nimport type * as rt from "@moq/moq-ffi/rt";\n'
                             "import * as Error_ from '@moq/moq-ffi/Error_';\n")
            check.write_text('import * as api from "./web/index.ts";\nconsole.log("./web/index.ts", await import("./web/rt.ts"));\n')
            self.assertEqual(package.check_program(check, "@moq/moq-ffi"),
                             'import * as api from "@moq/moq-ffi";\nconsole.log("./web/index.ts", await import("@moq/moq-ffi/rt"));\n')
            check.write_text("import * as api from /* binding */ './web/index.ts';\nimport(\n  // rt\n  './web/rt.ts');\n")
            self.assertEqual(package.check_program(check, "@moq/moq-ffi"),
                             "import * as api from /* binding */ '@moq/moq-ffi';\nimport(\n  // rt\n  '@moq/moq-ffi/rt');\n")
            check.write_text('import * as api from "./web/nested/index.ts";\n')
            with self.assertRaises(SystemExit):
                package.check_program(check, "@moq/moq-ffi")

    def test_check_directory_names_its_program(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "transcript.ts").write_text("")
            with self.assertRaises(SystemExit):
                package.check_program_in(tmp, ("check.ts",))
            (Path(tmp) / "check.ts").write_text("")
            self.assertEqual(package.check_program_in(tmp, ("check.ts",)), Path(tmp) / "check.ts")
            (Path(tmp) / "check.c").write_text("")
            (Path(tmp) / "check.cpp").write_text("")
            with self.assertRaises(SystemExit):
                package.check_program_in(tmp, ("check.c", "check.cpp"))

    def test_dart_check_lands_whole_beside_its_entry(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            check, bin_ = tmp / "check", tmp / "bin"
            check.mkdir()
            bin_.mkdir()
            (check / "transcript.dart").write_text("")
            with self.assertRaises(SystemExit):
                package.dart_check("moq", check, bin_)
            (check / "check.dart").write_text("void main() {}\n")
            package.dart_check("moq", check, bin_)
            self.assertEqual(sorted(p.name for p in bin_.iterdir()), ["check.dart", "transcript.dart"])
            # The entry is the consumer's own.
            (check / "main.dart").write_text("")
            with self.assertRaises(SystemExit):
                package.dart_check("moq", check, tmp / "other")

    def test_dart_without_a_check_calls_the_contract(self):
        with tempfile.TemporaryDirectory() as tmp:
            package.dart_check("moq", None, Path(tmp))
            program = (Path(tmp) / "check.dart").read_text()
            self.assertIn("symbol: 'moq_contract'", program)
            self.assertIn("package:moq/moq.dart", program)

    def test_python_check_imports_its_modules_alone(self):
        # The check's directory is on the path, and only it: not the working directory, and
        # not PYTHONPATH. The generated script reaches the check's functions as `__main__`.
        with tempfile.TemporaryDirectory() as tmp:
            check, elsewhere = Path(tmp) / "check", Path(tmp) / "elsewhere"
            check.mkdir()
            elsewhere.mkdir()
            (elsewhere / "stray.py").write_text("")
            (check / "check.py").write_text(
                "import importlib.util\n"
                "def hook():\n    return 'hooked'\n"
                "assert importlib.util.find_spec('stray') is None\n"
                "import transcript\ntranscript.script()\n")
            (check / "transcript.py").write_text("import __main__ as local\ndef script():\n    print(local.hook())\n")
            (Path(tmp) / "native.txt").write_bytes(b"hooked\n")
            with mock.patch.dict(os.environ, {"PYTHONPATH": str(elsewhere)}):
                package.consume_python(check, Path(tmp) / "native.txt", None)
            (Path(tmp) / "native.txt").write_bytes(b"other\n")
            with self.assertRaises(SystemExit):
                package.consume_python(check, Path(tmp) / "native.txt", None)



class ReactNative(unittest.TestCase):
    CMAKE = ("target_link_libraries(rust2_moq jsi reactnative react_codegen_Rust2MoqSpec\n"
             "\t${CMAKE_CURRENT_SOURCE_DIR}/../libs/android/${ANDROID_ABI}/libmoq.a log dl m)\n")
    PODSPEC = ('  s.source_files = "cpp/*.{h,cpp}", "ios/*.mm", "include/*.h"\n'
               '  s.vendored_frameworks = "libs/ios/moq.xcframework"\n'
               "  install_modules_dependencies(s)\nend\n")

    def test_names_beside_the_web_package(self):
        self.assertEqual(package.rn_package_name(info("/src"), "moq"), "@moq/moq-ffi-rn")
        for scope in ("Moq", "-moq", ""):
            with self.assertRaises(SystemExit):
                package.rn_package_name(info("/src"), scope)
        with self.assertRaises(SystemExit):
            package.rn_package_name(info("/src", name="Moq"), "moq")

    def test_cmake_links_what_rustc_names_beside_its_own(self):
        linked = package.rn_cmake(self.CMAKE, "moq", "-lunwind -ldl -llog -lunwind -ldl -lm -lc")
        self.assertIn("/libmoq.a log dl m unwind c)\n", linked)
        self.assertEqual(package.rn_cmake(self.CMAKE, "moq", "-ldl -llog"), self.CMAKE)
        with self.assertRaisesRegex(SystemExit, "update the packager"):
            package.rn_cmake(self.CMAKE.replace(" log dl m", " log"), "moq", "-ldl")
        with self.assertRaisesRegex(SystemExit, "unsupported"):
            package.rn_cmake(self.CMAKE, "moq", "-ldl -Wl,--as-needed")

    def test_podspec_links_frameworks_and_bundles_the_manifest(self):
        spec = package.rn_podspec(self.PODSPEC, "moq", "-framework Security -framework CoreFoundation -liconv -lSystem -lc -lm "
                                  "-framework Security", "Rust2MoqPrivacy")
        self.assertIn('  s.frameworks = ["Security", "CoreFoundation"]\n  s.libraries = ["iconv", "System", "c", "m"]\n'
                      '  s.resource_bundles = { "Rust2MoqPrivacy" => ["ios/PrivacyInfo.xcprivacy"] }\n'
                      "  install_modules_dependencies(s)\nend\n", spec)
        with self.assertRaisesRegex(SystemExit, "update the packager"):
            package.rn_podspec(self.PODSPEC.replace("moq.xcframework", "other.xcframework"), "moq", "-lc", "Rust2MoqPrivacy")
        with self.assertRaisesRegex(SystemExit, "unsupported"):
            package.rn_podspec(self.PODSPEC, "moq", "-lc -weak_framework Foo", "Rust2MoqPrivacy")

    def test_slices_agree_on_their_libraries(self):
        with tempfile.TemporaryDirectory() as tmp:
            one, two = Path(tmp) / "one.txt", Path(tmp) / "two.txt"
            one.write_text("-ldl -llog\n")
            two.write_text("-ldl -llog\n")
            self.assertEqual(package.agreed([one, two], "Android"), "-ldl -llog")
            two.write_text("-ldl -llog -lz\n")
            with self.assertRaisesRegex(SystemExit, "different native libraries"):
                package.agreed([one, two], "Android")

    def test_check_imports_the_package(self):
        with tempfile.TemporaryDirectory() as tmp:
            check = Path(tmp) / "check.ts"
            check.write_text('import * as moq from "./react-native/index.ts";\nimport * as Client from "./react-native/Client.ts";\n')
            self.assertEqual(package.check_program(check, "@moq/moq-ffi-rn", "react-native"),
                             'import * as moq from "@moq/moq-ffi-rn";\nimport * as Client from "@moq/moq-ffi-rn/Client";\n')
            check.write_text('import * as moq from "./react-native/nested/index.ts";\n')
            with self.assertRaises(SystemExit):
                package.check_program(check, "@moq/moq-ffi-rn", "react-native")

    def test_reads_the_app_log(self):
        log = object.__new__(package.Logcat)
        log.tag, log.what = "ReactNativeJS", "React Native app"
        log.lines, log.pid, log.vm_service = queue.Queue(), None, None
        for line in ("I/ReactNativeJS( 4321): Running \"Consumer\"", "I/ReactNativeJS( 4321): rust2: start",
                     "I/ReactNativeJS( 4321): rust2: aGk=", "I/flutter ( 4321): rust2: Ym9vbQ==",
                     "I/ReactNativeJS( 4321): rust2: exit 0", None):
            log.lines.put(line)
        with mock.patch("sys.stderr"):
            self.assertEqual(log.output(), b"hi")


class SizeReport(unittest.TestCase):
    def test_reports_each_package_and_library_and_their_total(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            lib = bytes(range(256)) * 64
            with zipfile.ZipFile(root / "a.aar", "w", zipfile.ZIP_DEFLATED) as z:
                z.writestr("jni/x86_64/libmoq.so", lib)
                z.writestr("classes.jar", b"x")
            with tarfile.open(root / "b.tgz", "w:gz") as t:
                info = tarfile.TarInfo("package/libs/android/x86/libmoq.a")
                info.size = len(lib)
                t.addfile(info, io.BytesIO(lib))
            (root / "pkg").mkdir()
            (root / "pkg/moq.dll").write_bytes(lib)
            (root / "pkg/readme").write_bytes(b"hi")
            report, over = package.size_report("All", [root / "a.aar", root / "b.tgz", root / "pkg"], "npm")
            self.assertEqual(over, [])
            self.assertIn(f"| **Total** | **{package.mib(sum(p.stat().st_size for p in root.rglob('*') if p.is_file()))}** |",
                          report)
            for name in ("a.aar/jni/x86_64/libmoq.so", "b.tgz/package/libs/android/x86/libmoq.a", "pkg/moq.dll"):
                self.assertIn(f"| `{name}` | {package.mib(len(lib))} |", report)
            self.assertNotIn("classes.jar", report)

    def test_names_each_package_over_the_limit(self):
        with tempfile.TemporaryDirectory() as root:
            big = Path(root) / "big.whl"
            with zipfile.ZipFile(big, "w") as z:
                z.writestr("x", b"")
            with mock.patch.dict(package.SIZE_LIMITS, {"pypi": 1}):
                _, over = package.size_report("Wheels", [big], "pypi")
            self.assertEqual(len(over), 1)
            self.assertIn("big.whl", over[0])

    def test_checks_a_go_module_unpacked_too(self):
        with tempfile.TemporaryDirectory() as root:
            module = Path(root) / "v1.0.0.zip"
            with zipfile.ZipFile(module, "w", zipfile.ZIP_DEFLATED) as z:
                z.writestr("m@v1.0.0/rt/libmoq_linux_amd64.a", bytes(4096))
            limit = module.stat().st_size + 1
            with mock.patch.dict(package.SIZE_LIMITS, {"go": limit, "npm": limit}):
                report, over = package.size_report("Go", [module], "go")
                self.assertEqual(package.size_report("npm", [module], "npm")[1], [])
            self.assertEqual(over, [f"m@v1.0.0 is 4096 bytes unpacked, {4096 / limit:.2%} of go's {package.mib(limit)} cap, "
                                    f"over the 100% threshold of {limit} bytes"])
            self.assertIn(f"| `m@v1.0.0` | {package.mib(module.stat().st_size)} | {package.mib(4096)} | {4096 / limit:.2%} |",
                          report)

    def test_alert_threshold_uses_exact_bytes_and_defaults_to_the_cap(self):
        with tempfile.TemporaryDirectory() as root, mock.patch.dict(package.SIZE_LIMITS, {"github": 1000}):
            asset = Path(root) / "a"
            asset.write_bytes(bytes(900))
            self.assertEqual(package.size_report("Assets", [asset], "github", 90)[1], [])
            asset.write_bytes(bytes(901))
            table, over = package.size_report("Assets", [asset], "github", 90)
            self.assertIn("90.10%", table)
            self.assertEqual(over, ["a is 901 bytes, 90.10% of github's 0.00 MiB cap, over the 90% threshold of 900 bytes"])
            self.assertEqual(package.size_report("Assets", [asset], "github")[1], [])

    def test_refuses_a_missing_package(self):
        with self.assertRaises(SystemExit):
            package.size_report("None", ["/nonexistent/package.tgz"])


class ReleasePin(unittest.TestCase):
    def test_only_cuts_on_release_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            def git(*args):
                return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false",
                                       *args], cwd=tmp, check=True, capture_output=True, text=True).stdout.strip()

            def commit(message):
                git("commit", "-q", "--allow-empty", "-m", message)
                return git("rev-parse", "HEAD")

            git("init", "-q", "-b", "main")
            before = commit("before release")
            root = commit("release created here")
            git("branch", "release")
            merged = commit("main, promoted")
            unreleased = commit("main, never promoted")
            git("switch", "-q", "release")
            git("merge", "-q", "--no-ff", "-m", "cut", merged)
            cut = git("rev-parse", "HEAD")
            backport = commit("backport")
            repo = Path(tmp).as_uri()
            # The caller's own check, which `init` writes, as its tagged run's step runs it.
            text = package.template(info("/src"), "Cargo.toml", root, "moq-dev/moq-swift-ffi", "moq.dev/moq-ffi")
            step = re.search(r"name: Pinned to a release cut\n.*?run: \|\n(.*?)\n\n", text, re.S).group(1)
            script = "set -eo pipefail\n" + textwrap.dedent(step).replace("https://github.com/kixel-ai/rust2", repo)
            bash = shutil.which("bash")
            for sha in (root, cut, backport, before, merged, unreleased):
                accepted = sha in (root, cut, backport)
                package.release_pin(repo, sha, root) if accepted else self.assertRaisesRegex(
                    SystemExit, "no cut", package.release_pin, repo, sha, root)
                if bash:
                    with tempfile.TemporaryDirectory() as work:
                        ran = subprocess.run([bash, "-c", script], cwd=work, capture_output=True, text=True,
                                             env={**os.environ, "RUST2": sha, "ROOT": root})
                    self.assertEqual(ran.returncode == 0, accepted, ran.stdout + ran.stderr)
            with self.assertRaisesRegex(SystemExit, "no full commit SHA"):
                package.release_pin(repo, cut[:12], root)


if __name__ == "__main__":
    unittest.main()
