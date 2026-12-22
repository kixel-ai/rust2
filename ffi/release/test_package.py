"""Tests of the release builder, including native toolchain probes where available."""

import base64
import contextlib
import hashlib
import importlib.util
import io
import json
import os
import platform
import plistlib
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
        "homepage": None, "authors": [], "lib": "moq", "dir": str(root), "workspace": str(root),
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
    (root / "Cargo.toml").write_bytes(f'[features]\npython = ["pyo3-ffi/abi3-py{floor}"]\n'.encode())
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


class Features(unittest.TestCase):
    @unittest.skipUnless(platform.system() == "Darwin" and platform.machine() == "arm64", "Apple Silicon linker")
    def test_dead_strip_assembly(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # Like OpenH264's mc_aarch64_neon.S, the second entry reads a constant before the first
            # with an assembler-resolved displacement. Splitting at either label breaks it.
            (root / "probe.s").write_text("""
                .text
                .p2align 2
            table:
                .long 42
                .globl _WelsFirst_AArch64_neon
            _WelsFirst_AArch64_neon:
                ret
                .globl _WelsLast_AArch64_neon
            _WelsLast_AArch64_neon:
                ldr w0, table
                ret
            """)
            (root / "probe.c").write_text("""
                extern int WelsLast_AArch64_neon(void);
                int media(void) { return WelsLast_AArch64_neon() != 42; }
                int main(void) { return MEDIA ? media() : 0; }
            """)
            obj = "probe_aarch64_neon.o"
            archive = root / "probe.a"
            clang = ["/usr/bin/xcrun", "--sdk", "macosx", "clang"]
            package.run(*clang, "-c", "probe.s", "-o", obj, cwd=root)
            package.run("/usr/bin/ar", "rcs", archive, obj, cwd=root)
            package.strip_neon(archive)
            for media in (0, 1):
                package.run(*clang, f"-DMEDIA={media}", "probe.c", archive, "-Wl,-dead_strip", "-o", "app", cwd=root)
                self.assertEqual("WelsLast" in package.output("/usr/bin/nm", "app", cwd=root), bool(media))
                package.run(root / "app")

    def test_exclusions(self):
        valid = {"aarch64-linux-android": ["mediacodec"]}
        self.assertEqual(package.exclusions(json.dumps(valid)), valid)
        for value in ('{"aarch64-android":[]}', '{"":[]}', '{"wasm32-wasip1":"x"}', 'not json'):
            with self.assertRaises(package.argparse.ArgumentTypeError):
                package.exclusions(value)

    def test_apple_archive_config(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertEqual(package.apple_archive_config(root, "aarch64-apple-darwin"), [])
            (root / "default").mkdir()
            (root / "default/Cargo.toml").touch()
            for target in ("aarch64-apple-darwin", "aarch64-apple-ios"):
                self.assertEqual(package.apple_archive_config(root, target),
                                 ["--config", 'profile.release.lto="thin"', "--config", "profile.release.codegen-units=16"])
            self.assertEqual(package.apple_archive_config(root, "aarch64-linux-android"), [])

    @mock.patch.dict(os.environ, {"CARGO_TERM_COLOR": "always"})
    def test_unified_dependencies_and_default_completeness(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            def crate(directory, name, body):
                (directory / "src").mkdir(parents=True)
                (directory / "src/lib.rs").touch()
                (directory / "Cargo.toml").write_text(
                    f'[package]\nname="{name}"\nversion="1.0.0"\nedition="2024"\n{body}')

            crate(root, "family", '[workspace]\n[features]\nmedia=["dep:mux"]\n[dependencies]\n'
                                  'net={path="net"}\nmux={path="mux",optional=true}\n')
            crate(root / "leaf", "leaf", '[features]\nextra=[]\n')
            crate(root / "net", "net", '[features]\nasync=[]\n[dependencies]\nleaf={path="../leaf"}\n')
            crate(root / "mux", "mux", '[dependencies]\nnet={path="../net",features=["async"]}\nleaf={path="../leaf",features=["extra"]}\n')
            target = "aarch64-apple-darwin"
            flags = package.default_args(root / "Cargo.toml", "", {}, target)
            self.assertEqual(flags[0], ["--no-default-features"])
            self.assertCountEqual(flags[1], [("net", "1.0.0", ["async"]), ("leaf", "1.0.0", ["extra"])])
            self.assertIsNone(package.default_args(root / "Cargo.toml", "", {target: ["media"]}, target))
            api = {kind: [] for kind in package.KINDS}
            api.update(targets=[target, target + "@default"], crates=["net", "mux"])
            api["objects"] = [{"home": {"krate": "net"}, "on": 3, "methods": [{"on": 3}]}]
            api["functions"] = [{"home": {"krate": "mux"}, "on": 1}]
            def eligible():
                (root / "api.json").write_text(json.dumps({"api": api}))
                return package.default_bindings(root, [target])
            self.assertEqual(eligible(), {"net"})
            api["objects"][0]["methods"][0]["on"] = 1
            self.assertFalse(eligible())

    def test_wheel_dependencies_and_native_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = export(root / "export")
            (source / "python/packages").mkdir()
            packages = {"net": "moq_net", "mux": "moq_mux"}
            for module in packages.values():
                (source / "python/packages" / f"{module}.py").write_text("import moq\n")
            package.python_bindings(info(root), source, root, packages, {"net"})
            for owner, native in (("net", "default"), ("mux", "all")):
                wheel, = root.glob(f"moq_{owner}-*.whl")
                package.check_wheel(wheel)
                with zipfile.ZipFile(wheel) as archive:
                    meta = archive.read(f"moq_{owner}-0.4.12.dist-info/METADATA").decode()
                    self.assertIn("Requires-Dist: moq-ffi-bindings==0.4.12", meta)
                    self.assertIn(f"Requires-Dist: moq-ffi-native-{native}==0.4.12", meta)
                    self.assertIn(f"moq_{owner}/__init__.py", archive.namelist())
                wheel = package.write_wheel(info(root), source, source / "Cargo.toml", "aarch64-apple-darwin", root, native)
                package.check_wheel(wheel)
                with zipfile.ZipFile(wheel) as archive:
                    self.assertIn(f"moq_native_{native}/libmoq.dylib", archive.namelist())
                    self.assertNotIn("moq/__init__.py", archive.namelist())

    def test_registry_collision(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = export(root / "export")
            (source / "python/packages").mkdir()
            (source / "python/packages/moq_net.py").touch()
            with self.assertRaisesRegex(SystemExit, "two Python packages named moq-net"):
                package.python_bindings(info(root), source, root, {"a": "moq_net", "b": "moq__net"}, set())

    def test_platform_floor(self):
        with tempfile.TemporaryDirectory() as tmp:
            manifest = Path(tmp) / "Cargo.toml"
            manifest.write_text('[workspace]\n[package]\nname="video"\nversion="1.0.0"\nedition="2024"\n'
                                '[features]\ndefault=["software"]\nsoftware=[]\nmediacodec=[]\nother=[]\n')
            (Path(tmp) / "src").mkdir()
            (Path(tmp) / "src/lib.rs").touch()
            android = "aarch64-linux-android"
            limits = {android: ["mediacodec"]}
            def enabled(request, target):
                flags = package.feature_args(manifest, request, limits, target)
                return json.loads(package.output("cargo", "metadata", "--format-version", "1", "--manifest-path",
                                                 manifest, *flags))["resolve"]["nodes"][0]["features"]
            self.assertEqual(enabled("", android), ["default", "other", "software"])
            self.assertEqual(enabled("mediacodec", android), ["default", "software"])
            self.assertEqual(enabled("mediacodec", "aarch64-apple-ios"), ["default", "mediacodec", "software"])
            self.assertEqual(enabled("", "aarch64-apple-ios"), ["default", "mediacodec", "other", "software"])
            manifest.write_text(manifest.read_text().replace('default=["software"]',
                                                             'default=["mobile"]\nmobile=["software","mediacodec"]'))
            self.assertEqual(enabled("", android), ["other", "software"])
            self.assertEqual(enabled("mobile", android), ["software"])
            self.assertEqual(enabled("other", android), ["other", "software"])
            with self.assertRaisesRegex(SystemExit, "unknown"):
                package.feature_args(manifest, "", {android: ["unknown"]}, android)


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
                getter.update(leaf=True, no_block=True, no_foreign_callback=True)
                open_track.update(leaf=True, no_block=False, no_foreign_callback=False)
            track = {**record("Track"), "methods": [getter], "traits": {"eq": True, "hash": True},
                     "opaque": {"size": 16, "align": 8, "dense": proven, "lifetimes": 0, "foreign": False}}
            if proven:
                track["trivial_drop"] = True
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
            wheel = package.write_wheel(info(root), built, library, "x86_64-unknown-linux-gnu", out)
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

    def test_refuses_a_legacy_license(self):
        with self.assertRaises(SystemExit):
            package.metadata(info("/src", license="MIT/Apache-2.0"), 11)

    def test_directory_entries_are_not_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            library = root / "libmoq.dylib"
            library.write_bytes(b"\xcf\xfa\xed\xfe")
            wheel = package.write_wheel(info(root), export(root / "export"), library, "aarch64-apple-darwin", root)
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
            wheel = package.write_wheel(info(root), export(root / "export"), library, "x86_64-pc-windows-msvc", root)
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
            # The abi3 feature's, beside the generated crate's other Python features.
            self.assertEqual(package.python_floor(built), 12)


class Reproducible(unittest.TestCase):
    def wheel(self, root, **touch):
        """A wheel built from inputs of the given mtimes, whose repair tool put its files in any order and time."""
        built = export(root / "export")
        library = root / "libmoq.so"
        library.write_bytes(b"\x7fELF")
        for path in (library, built / "python/moq.py"):
            os.utime(path, (touch.get("time", 0), touch.get("time", 0)))
        return package.write_wheel(info(root), built, library, "x86_64-unknown-linux-gnu", root)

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

    def test_the_web_module_builds_with_the_flags_its_check_had(self):
        simd = "-Ctarget-feature=+simd128"
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {"CARGO_HOME": tmp + "/home"}):
            for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
                os.environ.pop(key, None)
            profile = {"CARGO_PROFILE_RELEASE_OPT_LEVEL": "s"}
            with mock.patch.object(package, "rust2_ffi") as ran:
                package.exporter("Cargo.toml", "", "--target", package.WEB_TARGET, "--out", tmp, env=profile)
                package.exporter("Cargo.toml", "", "--target", "x86_64-unknown-linux-gnu", "--out", tmp)
            web, native = (call.kwargs["env"] for call in ran.call_args_list)
            # The target's own, which leave the exporter's host build alone; the check takes the build's profile.
            self.assertEqual(web["CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS"], simd)
            self.assertEqual(web["CARGO_PROFILE_RELEASE_OPT_LEVEL"], "s")
            self.assertNotIn("CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS", native)
            flags = package.web_env(info(tmp), Path(tmp) / "export", profile)
            self.assertEqual(flags["CARGO_PROFILE_RELEASE_OPT_LEVEL"], "s")
            self.assertEqual(flags["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")[-1], simd)
            # A caller's flags, which cargo prefers to the target's, carry it in the check and the build alike.
            for key, value, want in [("RUSTFLAGS", "--cfg foo", "--cfg foo " + simd),
                                     ("CARGO_ENCODED_RUSTFLAGS", "--cfg\x1ffoo", "--cfg\x1ffoo\x1f" + simd),
                                     ("CARGO_ENCODED_RUSTFLAGS", "", simd)]:
                with self.subTest(key=key, value=value), mock.patch.dict(os.environ, {key: value}), \
                        mock.patch.object(package, "rust2_ffi") as ran:
                    package.exporter("Cargo.toml", "", "--target", package.WEB_TARGET, "--out", tmp)
                    self.assertEqual(ran.call_args.kwargs["env"][key], want)
                    built = package.web_env(info(tmp), Path(tmp) / "export", {})["CARGO_ENCODED_RUSTFLAGS"].split("\x1f")
                    self.assertEqual([flag for flag in built if not flag.startswith("--remap")], want.replace(" ", "\x1f").split("\x1f"))

    def test_the_web_proof_names_its_target_features(self):
        with tempfile.TemporaryDirectory() as tmp:
            build = Path(tmp) / "build.rs"
            build.write_text('const CHECKED: &[(&str, &str)] = &[("TARGET_FEATURE", "bulk-memory,simd128,sign-ext")];\n')
            self.assertTrue(package.proves(tmp, "simd128"))
            build.write_text('const CHECKED: &[(&str, &str)] = &[("TARGET_FEATURE", "bulk-memory,simd1280")]; // simd128\n')
            self.assertFalse(package.proves(tmp, "simd128"))
            # No check to match, as where `bench` sets debug assertions beside `release`: nothing is proven either way.
            build.write_text("const CHECKED: &[Checked] = &[];\n")
            self.assertTrue(package.proves(tmp, "simd128"))

    def test_the_exporter_builds_at_its_own_opt_level(self):
        with mock.patch.object(package, "run") as ran:
            ran.return_value.stdout = b'{"target":{"name":"rust2-extract"},"executable":"/build/helper"}'
            package.rust2_ffi("--target", package.WEB_TARGET, env={"CARGO_PROFILE_RELEASE_OPT_LEVEL": "s"})
        helper, cli = ran.call_args_list
        self.assertEqual(helper.kwargs["cwd"], package.ROOT / "nightly")
        self.assertIn("rust2-extract", helper.args)
        self.assertEqual(cli.kwargs["cwd"], package.ROOT)
        self.assertEqual(cli.kwargs["env"]["RUST2_EXTRACT"], "/build/helper")
        args = [str(a) for a in ran.call_args.args]
        self.assertIn("profile.release.opt-level=3", args[:args.index("--", args.index("rust2-ffi"))])
        self.assertEqual(ran.call_args.kwargs["env"]["CARGO_PROFILE_RELEASE_OPT_LEVEL"], "s")

    def test_std_only_runs_stable(self):
        with mock.patch.object(package, "run") as ran:
            package.rust2_ffi("--std", "std")
        ran.assert_called_once()
        self.assertEqual(ran.call_args.kwargs["cwd"], package.ROOT)
        self.assertIn("rust2-ffi", ran.call_args.args)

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


def ar(*members):
    out = b"!<arch>\n"
    for name, body, *date in members:
        field = name if name.startswith("/") else name + "/"
        out += f"{field:<16}{date[0] if date else 0:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n".encode() + body + b"\n" * (len(body) % 2)
    return out


class Archive(unittest.TestCase):
    def test_same_names_the_changed_coff_member_in_a_zip(self):
        with tempfile.TemporaryDirectory() as tmp:
            roots = Path(tmp) / "one", Path(tmp) / "two"
            for root, body in zip(roots, (b"abc", b"abd")):
                (root / "c").mkdir(parents=True)
                with zipfile.ZipFile(root / "c/api.zip", "w") as archive:
                    archive.writestr("lib/api.lib", ar(
                        ("//", b"api.long-object-name.obj\0other.obj\0"), ("/0", body), ("/25", b"same")))
            with self.assertRaisesRegex(SystemExit, r"api\.long-object-name\.obj: .*first differing byte 2"):
                package.same(*roots)

    def test_members_that_differ_are_named(self):
        one = ar(("a.o", b"same"), ("b.o", b"before"))
        two = ar(("a.o", b"same"), ("b.o", b"before", 5))
        lines = package.ar_diff(one, two)
        self.assertEqual(len(lines), 1)
        self.assertIn("b.o", lines[0])


class ImportNames(unittest.TestCase):
    def test_only_the_import_library_loses_its_random_directory(self):
        imported = b"_head_D__a_x_out_rustc4TX99l_kernel32_dll_imports_lib\x00"
        data = b"_out_rustcAbCdEf_kernel32_dll_imports_lib is a string the crate returns"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "lib.a"
            path.write_bytes(ar(("", imported), ("kernel32.dllh.o", imported), ("api.o", data)))
            package.fix_import_names(path)
            members = package.ar_members(path.read_bytes())
            self.assertEqual(members["kernel32.dllh.o"][0], imported.replace(b"4TX99l", b"000000"))
            self.assertEqual(members["api.o"][0], data)

    def test_any_imported_files_lose_it_too(self):
        exe = b"_head_D__a_x_out_rustcffeyij_ntoskrnl_exe_imports_lib\x00"
        drv = b"_head_D__a_x_out_rustcwN6OqG_winspool_drv_imports_lib\x00"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "lib.a"
            path.write_bytes(ar(("", exe + drv), ("nt.exes12.o", exe), ("ws.drvh.o", drv)))
            package.fix_import_names(path)
            members = package.ar_members(path.read_bytes())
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
            names = {"Swift": {"crate net": "Net"}, "Kotlin": {"crate net": "net"}, "Python": {}}
            for root in (first, second):
                (root / "api.json").write_text(json.dumps({"names": names}))
                for source in ("swift/packages/Net.swift", "kotlin/packages/net.kt"):
                    (root / source).parent.mkdir()
                    (root / source).touch()
            for source in ("swift/packages/App.swift", "kotlin/packages/app.kt"):
                (first / source).write_text("handwritten")
            self.assertEqual(package.digest(first, "moq"), package.digest(second, "moq"))
            (second / "swift/packages/Net.swift").write_text("generated")
            self.assertNotEqual(package.digest(first, "moq"), package.digest(second, "moq"))
            (second / "swift/packages/Net.swift").write_text("")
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
                self.assertIn(f"require {package.STD_GO} v{package.std_version('go')}\n", z.read(prefix + "go.mod").decode())
                self.assertNotIn(b"#cgo", z.read(prefix + "rt/rt.go"))
                self.assertFalse(any(n.endswith(".a") for n in z.namelist()))
                self.assertEqual(z.read(prefix + "rt/link_darwin_arm64.go").decode(),
                                 '//go:build darwin && !ios && arm64\n\npackage rt\n\n'
                                 'import _ "moq.dev/moq-ffi/internal/darwin_arm64/v2"\n')
            for platform in package.GO_TARGETS.values():
                native = f"moq.dev/moq-ffi/internal/{platform}/v2"
                with zipfile.ZipFile(proxy / native / "@v" / f"{version}.zip") as z:
                    prefix = f"{native}@{version}/"
                    self.assertEqual({n.removeprefix(prefix) for n in z.namelist()},
                                     {"LICENSE-MIT", "go.mod", "archive.go", f"libmoq_{platform}.a"})
                    self.assertIn(f'LDFLAGS: ${{SRCDIR}}/libmoq_{platform}.a -lgcc_s -lc', z.read(prefix + "archive.go").decode())

            package.go_modules(facts, built, root / "libs", root / "again")
            package.same(proxy, root / "again")
            (root / "again" / archives[0].relative_to(proxy)).with_suffix(".mod").write_text("changed")
            with self.assertRaisesRegex(SystemExit, "other bytes"):
                package.same(proxy, root / "again")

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
                    self.assertIn(f"require {package.STD_GO} v{abi}.2.0\n", mod)
                    self.assertEqual(mod.count(package.STD_GO), 1)

            # A normal consumer resolves requirements through the proxy, across all tags.
            consumer = root / "consumer"
            consumer.mkdir()
            (consumer / "go.mod").write_text(f"module consumer\n\ngo 1.24\n\nrequire {module} {version}\n")
            (consumer / "main.go").write_text(f'package main\n\nimport _ "{module}/rt"\n\nfunc main() {{}}\n')
            env = {**os.environ, "GOPROXY": proxy.as_uri(), "GOSUMDB": "off", "GOMODCACHE": str(root / "cache"),
                   "GOWORK": "off", "GOTOOLCHAIN": "local", "GOFLAGS": "", "GONOPROXY": "none"}
            subprocess.run(["go", "mod", "tidy"], cwd=consumer, env=env, check=True, capture_output=True)
            for archive in [main, *archives]:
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

    def test_upgrades_and_downgrades_link_the_matching_archive(self):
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

            check = root / "check"
            check.mkdir()
            (check / "check.go").write_text('package main\nimport "fmt"\nimport "moq/rt"\n'
                                            'func main() { fmt.Println("moq/rt", rt.Answer()) }\n')
            (root / "native").write_text("moq/rt 2\n", newline="\n")
            package.consume_go(release / "proxy", check, root / "native", "moq")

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
            for version, answer in [("v1.0.0", 1), ("v1.1.0", 2)]:
                go("get", f"{module}@{version}")
                go("mod", "tidy")
                selected = go("list", "-m", "all").splitlines()
                self.assertIn(f"{module} {version}", selected)
                for platform in package.GO_TARGETS.values():
                    self.assertIn(f"{module}/internal/{platform} {version}", selected)
                self.assertEqual(go("run", "."), f"{answer}\n")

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
            # Include Swift's module map too, which the builder rewrites for SwiftPM.
            for path in ("ffi/release/package.py", "ffi/release/backend.py", "ffi/release/std.json", "ffi/c/runtime/std.h",
                         "ffi/c/runtime/std.hpp", "ffi/py/runtime/std.py",
                         *(f"ffi/kt/runtime/{Path(name).name}" for name in package.STD_FILES["kotlin"]),
                         "ffi/swift/runtime/std.swift", "ffi/swift/runtime/module.modulemap",
                         "LICENSE-APACHE", "LICENSE-MIT",
                         *(f"{package.STD_GO_DIR}/{name}" for name in package.std_go_files())):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(package.ROOT / path, root / path)
            versions, header, license = root / "ffi/release/std.json", root / "ffi/c/runtime/std.h", root / "LICENSE-MIT"
            kotlin, module = root / "ffi/kt/runtime/types.kt", root / "ffi/py/runtime/std.py"
            swift = root / "ffi/swift/runtime/std.swift"
            version = package.std_version("c")
            abi, patch = package.std_parts("c", version)
            expected = {"c": version, "go": package.std_version("go"),
                        "kotlin": package.std_version("kotlin"),
                        "python": package.std_version("python"), "swift": package.std_version("swift")}

            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
                               cwd=root, check=True, capture_output=True)

            git("init", "-q")
            git("add", ".")
            git("commit", "-q", "-m", "base")
            files = {"c": {"include/rust2/std.h": header, "include/rust2/std.hpp": root / "ffi/c/runtime/std.hpp"},
                     "kotlin": {name: kotlin.parent / Path(name).name for name in package.STD_FILES["kotlin"]},
                     "python": {"rust2_std/__init__.py": module},
                     "swift": {"Sources/Rust2Std/std.swift": swift, "Sources/CRust2Std/include/rust2/std.h": header}}
            # The base's builder writes the same packages each time a commit is checked, so each
            # commit's build of them runs once rather than once per check.
            builds, build, built = Path(self.enterContext(tempfile.TemporaryDirectory())), package.std_built_at, {}

            def built_once(base, _tmp, languages):
                commit = subprocess.run(["git", "rev-parse", "--verify", f"{base}^{{commit}}"], cwd=root, check=True,
                                        capture_output=True, text=True).stdout.strip()
                key = (commit, *languages)
                if key not in built:
                    (builds / "-".join(key)).mkdir()
                    built[key] = build(base, builds / "-".join(key), languages)
                return built[key]

            with (mock.patch.object(package, "ROOT", root), mock.patch.object(package, "STD_VERSIONS", versions),
                  mock.patch.object(package, "SWIFT_RUNTIME", swift.parent),
                  mock.patch.object(package, "STD_FILES", files), mock.patch.object(package, "STD_EXPORTED", ()),
                  mock.patch.object(package, "std_built_at", built_once)):
                self.assertEqual(package.std_check("HEAD"), expected)
                # Bytes, so a Windows checkout's line endings stay as they are.
                for changed, name, language in ((header, "include/rust2/std.h", "c"),
                                                (kotlin, "rust2/std/types.kt", "kotlin"),
                                                (module, "rust2_std/__init__.py", "python"),
                                                (swift, "Sources/Rust2Std/std.swift", "swift"),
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
                for changed in (license, kotlin, module):
                    original = changed.read_bytes()
                    changed.write_bytes(original.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n"))
                    self.assertEqual(package.std_check("HEAD"), expected)
                    changed.write_bytes(original)
                # The next patch, which release lacks, changes freely, on main or as a backport.
                bumped = {**expected, "c": f"0.{abi}.{patch + 1}"}
                # Only the C package changes. std.h would change the Swift package too.
                hpp = files["c"]["include/rust2/std.hpp"]
                hpp.write_bytes(hpp.read_bytes() + b"\n")
                versions.write_text(json.dumps(bumped))
                self.assertEqual(package.std_check("HEAD"), bumped)
                git("commit", "-qam", "next")
                versions.write_text(json.dumps(expected))
                with self.assertRaisesRegex(SystemExit, f"older than 0.{abi}.{patch + 1}, which HEAD holds"):
                    package.std_check("HEAD")
                # A missing release would pass every version as unreleased.
                with self.assertRaisesRegex(SystemExit, "origin/release names no commit"):
                    package.std_check("origin/release")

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
                self.assertEqual(archive.namelist(), ["rust2/std/handle.kt", "rust2/std/refs.kt", "rust2/std/std.kt",
                                                      "rust2/std/types.kt", "META-INF/LICENSE-APACHE",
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
            for path in ("ffi/release/std.json", "ffi/c/runtime/std.h", "LICENSE-APACHE", "LICENSE-MIT",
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
            files = {"c": {"include/rust2/std.h": root / "ffi/c/runtime/std.h"}}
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

    def test_the_c_package_is_the_headers_found_two_ways(self):
        with tempfile.TemporaryDirectory() as tmp:
            archive = package.std_c(Path(tmp))
            again = package.std_c(Path(tmp) / "again")
            self.assertEqual(archive.read_bytes(), again.read_bytes())
            with tarfile.open(archive) as tar:
                names = set(tar.getnames())
            root = f"rust2-std-{package.std_version('c')}"
            for path in ("include/rust2/std.h", "include/rust2/std.hpp", "lib/cmake/rust2_std/rust2_std-config.cmake",
                         "lib/pkgconfig/rust2_std.pc", "LICENSE-MIT"):
                self.assertIn(f"{root}/{path}", names)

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
    def test_msvc_c_config_reuses_matching_package_specs(self):
        with tempfile.TemporaryDirectory() as raw, mock.patch.dict(os.environ, CARGO_PROFILE_RELEASE_LTO="fat"):
            manifest = Path(raw) / "Cargo.toml"
            manifest.with_name("Cargo.lock").write_text('[[package]]\nname = "rust2-std"\nversion = "0.4.2"\n')
            for version, spec in (("1.0.0", "x:1.0.0"), ("1.0.0", "x@1.0.0"), ("1.0.0", "x@1"),
                                  ("1.0.0-rc.1+build", "x:1.0.0-rc.1")):
                manifest.write_text('[package]\nname = "x-ffi"\nversion = "0.0.0+abc"\n'
                                    '[profile.release.package."x@2"]\nopt-level = 1\n'
                                    f'[profile.release.package."{spec}"]\nopt-level = 2\ncodegen-units = 8\n'
                                    '[profile.release.package."rust2-std@0.4"]\ndebug = true\n')
                expected = [arg for key in ("rust2-std@0.4", spec, "x-ffi")
                            for arg in ("--config", f'profile.release.package."{key}".codegen-units=1')]
                self.assertEqual(package.msvc_c_config(info(raw, name="x", version=version), manifest), expected, spec)

            # A bare x would collide with the override for the other resolved version.
            manifest.write_text('[package]\nname = "x-ffi"\nversion = "0.0.0+abc"\n'
                                '[profile.release.package."x@1"]\nopt-level = 2\n')
            self.assertIn('profile.release.package."x@1.0.0-rc.1".codegen-units=1',
                          package.msvc_c_config(info(raw, name="x", version="1.0.0-rc.1"), manifest))

    def test_msvc_c_config_turns_off_only_unrequested_lto(self):
        units = [arg for package in ("rust2-std", "x", "x-ffi")
                 for arg in ("--config", f'profile.release.package."{package}".codegen-units=1')]
        off = ["--config", 'profile.release.lto="off"', *units]
        with tempfile.TemporaryDirectory() as raw, mock.patch.dict(os.environ):
            os.environ.pop("CARGO_PROFILE_RELEASE_LTO", None)
            manifest = Path(raw) / "Cargo.toml"
            crate = info(raw, name="x")
            # Unset or false is local ThinLTO, which moves the panic descriptor between objects.
            for profile in ("", "[profile.release]\nopt-level = 3\n", "[profile.release]\nlto = false\n",
                            '[profile.release]\nlto = "false"\n'):
                manifest.write_text(f'[package]\nname = "x"\n\n{profile}')
                self.assertEqual(package.msvc_c_config(crate, manifest), off, profile)
            # LTO the profile asks for, or turns off itself, stays as it says.
            for lto in ("true", '"fat"', '"thin"', '"off"'):
                manifest.write_text(f'[package]\nname = "x"\n\n[profile.release]\nlto = {lto}\n')
                self.assertEqual(package.msvc_c_config(crate, manifest), units, lto)
            # The environment overrides the profile, as it does for cargo.
            os.environ["CARGO_PROFILE_RELEASE_LTO"] = "false"
            self.assertEqual(package.msvc_c_config(crate, manifest), off)
            manifest.write_text('[package]\nname = "x"\n')
            for lto in ("true", "fat", "thin"):
                os.environ["CARGO_PROFILE_RELEASE_LTO"] = lto
                self.assertEqual(package.msvc_c_config(crate, manifest), units, lto)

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
        self.assertEqual(config.count('INTERFACE_COMPILE_FEATURES "c_std_11;cxx_std_23"'), 2)
        self.assertIn('VERSION_LESS "0.4.0"', package.cmake_version(info("/src")))
        prerelease = info("/src", version="2.0.0-rc.1")
        self.assertIn("set(PACKAGE_VERSION_COMPATIBLE FALSE)\n", package.cmake_version(prerelease))
        self.assertNotIn("VERSION_LESS", package.cmake_version(prerelease))
        windows = package.cmake_config(info("/src"), "x86_64-pc-windows-msvc",
                                       package.c_files("moq", "x86_64-pc-windows-msvc", "0.4.12"),
                                       [("lib", "ntdll"), ("flag", "/defaultlib:msvcrt")])
        self.assertIn('IMPORTED_IMPLIB "${_moq_prefix}/lib/moq.dll.lib"', windows)
        self.assertIn("INTERFACE_LINK_OPTIONS [==[/defaultlib:msvcrt]==]", windows)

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
                                                   "api_buf_free\napi_ref_bytes c\napi_ü̈\n", encoding="utf-8")
            self.assertEqual(package.c_abi(export, "x86_64-unknown-linux-gnu"), {"api_Batch_drop_signal", "api_buf_free", "api_ü̈"})
            # What only C calls stays out of every static library but the C and C++ one's.
            self.assertEqual(package.c_abi(export, "x86_64-unknown-linux-gnu", ("c",)),
                             {"api_Batch_drop_signal", "api_buf_free", "api_ref_bytes", "api_ü̈"})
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

    def test_a_free_threaded_python_stops_before_cargo(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (root / "PKG-INFO").write_text("Name: auditcheck\nVersion: 0.1.0\n")
        (root / "binding").mkdir()
        (root / "binding/Cargo.toml").write_text('[lib]\nname = "auditcheck"\n'
                                                '[features]\npython = ["pyo3-ffi/abi3-py310"]\n')
        (root / "pyproject.toml").write_text(package.pyproject(["x86_64-unknown-linux-gnu"]))
        with mock.patch.object(Path, "cwd", return_value=root), \
                mock.patch.object(backend.sys, "platform", "linux"), \
                mock.patch.object(backend.platform, "machine", return_value="x86_64"), \
                mock.patch.object(backend.struct, "calcsize", return_value=8), \
                mock.patch.object(backend.sysconfig, "get_platform", return_value="linux-x86_64"), \
                mock.patch.object(backend.sysconfig, "get_config_var",
                                  side_effect={"HOST_GNU_TYPE": "x86_64-pc-linux-gnu", "Py_GIL_DISABLED": 1}.get), \
                mock.patch.object(backend.subprocess, "run") as run, \
                mock.patch.dict(os.environ, CARGO_BUILD_TARGET="x86_64-unknown-linux-gnu", clear=True):
            with self.assertRaisesRegex(SystemExit, "free-threaded"):
                backend.build_wheel(root)
        run.assert_not_called()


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
        self.assertIn('"$XCFRAMEWORK" release/api.json dist/c/* symbols/*', text)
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
        self.assertIn("@moq/moq-ffi on npm: delete both lines to ship none.", shipped)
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
    def test_family_publication(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = export(root / "export")
            targets = [*package.JVM_TARGETS, *package.ANDROID_TARGETS]
            full = (1 << len(targets)) - 1
            api = {kind: [] for kind in package.KINDS}
            api.update(targets=targets + [t + "@default" for t in targets], crates=["net", "mux"])
            api["functions"] = [{"home": {"krate": "mux"}, "on": full}]
            names = {"Python": {"crate net": "moq_net", "crate mux": "moq_mux"},
                     "Kotlin": {"crate net": "net", "crate mux": "mux"}}
            (source / "kotlin/packages").mkdir()
            bindings = {}
            for owner in ("net", "mux"):
                (source / "kotlin/packages" / f"{owner}.kt").write_text(f"package moq.{owner}\n")
                bindings[owner] = [(f"moq/{owner}/Entry.class", b"entry", 0o644)]
            (source / "api.json").write_text(json.dumps({"api": api, "names": names}))
            for variant, data in [("", b"all"), ("default", b"default")]:
                libs = root / "libs" / variant
                for target in package.JVM_TARGETS:
                    (libs / "jvm" / target).mkdir(parents=True)
                    (libs / "jvm" / target / package.library_name("moq", target)).write_bytes(data)
                for abi in package.ANDROID_TARGETS.values():
                    for part in ("android", "android-symbols"):
                        (libs / part / abi).mkdir(parents=True)
                        (libs / part / abi / "libmoq.so").write_bytes(data)
            args = package.argparse.Namespace(manifest_path=root, group="dev.moq", export=source, libs=root / "libs",
                                              out=root / "repo", sbom=source / "api.json", symbols=root / "symbols")
            classes = [("moq/_Native.class", b"binding", 0o644)]
            with mock.patch.object(package, "facts", return_value=info(root)), \
                    mock.patch.object(package, "kotlin_classes", return_value=(classes, "1.10.2", bindings)), \
                    mock.patch.object(package, "xz", side_effect=lambda data, target: data):
                package.maven(args)
            self.assertEqual(package.maven_coordinates(args.out)[:3], ("dev.moq", "moq-ffi", "0.4.12"))
            for owner, version in (("net", "[0.4.12.0, 0.4.12.1]"), ("mux", "[0.4.12.1]")):
                with zipfile.ZipFile(root / "symbols/moq-ffi-0.4.12-android-symbols-default.zip") as symbols:
                    self.assertEqual(symbols.read("arm64-v8a/libmoq.so"), b"default")
                with zipfile.ZipFile(next(args.out.rglob(f"moq-{owner}-0.4.12.jar"))) as jar:
                    self.assertEqual(jar.namelist(), [f"moq/{owner}/Entry.class"])
                module, = args.out.rglob(f"moq-{owner}-*.module")
                dependencies = json.loads(module.read_text())["variants"][0]["dependencies"]
                self.assertEqual(dependencies[1]["version"]["strictly"], version)
            for suffix, data in (("0", b"default"), ("1", b"all")):
                aar, = args.out.rglob(f"moq-ffi-native-0.4.12.{suffix}.aar")
                with zipfile.ZipFile(aar) as archive:
                    self.assertEqual(archive.read("jni/arm64-v8a/libmoq.so"), data)

    @unittest.skipUnless(shutil.which("gradle"), "needs Gradle")
    def test_gradle_family_resolution(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "settings.gradle").touch()
            for version in ("1.0.0", "1.0.1-rc.1"):
                for project, release, deps in [
                    ("native", version + ".0", []), ("native", version + ".1", []),
                    ("net", version, [("dev.moq", "native", package.native_versions(version, True))]),
                    ("mux", version, [("dev.moq", "native", package.native_versions(version, False))]),
                ]:
                    path = root / "repo/dev/moq" / project / release
                    path.mkdir(parents=True)
                    name = f"{project}-{release}"
                    files = {name + suffix: b"" for suffix in (".jar", ".aar", "-sources.jar", "-javadoc.jar")}
                    for file in files:
                        (path / file).touch()
                    (path / f"{name}.module").write_bytes(package.gradle_module("dev.moq", project, release, deps, files))
                (path.parent.parent / "native/maven-metadata.xml").write_text(
                    package.maven_metadata("dev.moq", "native", version + ".1", [version + ".0", "1.0.0.0", "1.0.0.1"]))
            (root / "build.gradle").write_text("""
repositories { maven { url = uri("repo"); metadataSources { gradleMetadata() } } }
def nativeVersions = { deps ->
    def conf = configurations.detachedConfiguration(*deps.collect { dependencies.create("dev.moq:$it") })
    conf.attributes {
        attribute(Usage.USAGE_ATTRIBUTE, objects.named(Usage, "java-api"))
        attribute(LibraryElements.LIBRARY_ELEMENTS_ATTRIBUTE, objects.named(LibraryElements, "jar"))
    }
    conf.resolve().findAll { it.name.startsWith("native-") }*.name
}
for (v in ["1.0.0", "1.0.1-rc.1"]) {
    assert nativeVersions(["net:$v"]) == ["native-${v}.0.jar"]
    assert nativeVersions(["net:$v", "mux:$v"]) == ["native-${v}.1.jar"]
}
try {
    nativeVersions(["net:1.0.0", "mux:1.0.1-rc.1"])
    throw new AssertionError("Gradle accepted incompatible releases")
} catch (org.gradle.api.artifacts.ResolveException expected) {
    assert expected.message.contains("resolve")
}
""")
            package.run("gradle", "--no-daemon", "--offline", "--quiet", "help", cwd=root)

    def test_native_pins(self):
        for version in ("1.0.1", "1.0.2-rc.1"):
            for eligible, pin in [(True, f"[{version}.0, {version}.1]"), (False, f"[{version}.1]")]:
                deps = [("dev.moq", "moq-native", package.native_versions(version, eligible))]
                files = {f"net-{version}{suffix}": b"" for suffix in (".jar", ".aar", "-sources.jar", "-javadoc.jar")}
                module = json.loads(package.gradle_module("dev.moq", "net", version, deps, files))
                for variant in module["variants"]:
                    if "dependencies" in variant:
                        want = {"strictly": pin}
                        if eligible:
                            want["prefers"] = f"{version}.0"
                        self.assertEqual(variant["dependencies"][0]["version"], want)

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
    def test_web_variants(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            web = web_export(root / "export")
            default = root / "default.wasm"
            default.write_bytes(b"default")
            npm = package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out", default)
            manifest = json.loads((npm / "package.json").read_text())
            self.assertIn("moq.default.wasm", manifest["files"])
            self.assertEqual((npm / manifest["exports"]["./moq.default.wasm"]).read_bytes(), b"default")
            self.assertEqual((npm / "moq.wasm").read_bytes(), (root / "export/moq.wasm").read_bytes())

    def test_web_family(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "export"
            web = web_export(source)
            (web / "index.js").write_text('export const load = (source = new URL("./moq.wasm", import.meta.url)) => source;\n'
                                          'export const unload = () => {};\nexport const muxRead = () => 0;\n'
                                          'const default$ = () => 7;\nexport { default$ as default };\n')
            (web / "Session.js").write_text('const make = () => 42;\nexport { make as default };\n')
            (web / "Session.d.ts").write_text('export default function make(): number;\n')
            (web / "Café.js").write_text('export const name = "café";\n', encoding="utf-8")
            (web / "Café.d.ts").write_text('export declare const name: string;\n', encoding="utf-8")
            manifest = json.loads((web / "package.json").read_text())
            manifest["exports"].update({"./moq.wasm": "./moq.wasm", "./*": {"types": "./*.d.ts", "default": "./*.js"}})
            (web / "package.json").write_text(json.dumps(manifest))
            api = {kind: [] for kind in package.KINDS}
            target = package.WEB_TARGET
            api.update(targets=[target, target + "@default"], crates=["net", "mux"])
            api["functions"] = [{"home": {"krate": "mux"}, "on": 1, "path": ["mux", "read"]}]
            names = {"C": {"prefix": "moq"},
                     "TypeScript": {"fn mux::read": "muxRead", "crate net": "moq-net", "crate mux": "moq-mux"}}
            for crate, surface in [("net", ""), ("mux", 'export { muxRead } from "../../index.js";\nexport * as Café from "../../Café.js";\n')]:
                for suffix in ("js", "d.ts"):
                    entry = web / "packages" / f"moq-{crate}" / f"index.{suffix}"
                    entry.parent.mkdir(parents=True, exist_ok=True)
                    entry.write_text('export { load, unload } from "../../index.js";\n' + surface, encoding="utf-8")
            (source / "api.json").write_text(json.dumps({"api": api, "names": names}))
            default = root / "default.wasm"
            default.write_bytes(b"default")
            npm = package.web_package(info(root), web, source / "moq.wasm", "moq", root / "out", default)
            packages = package.web_family(npm, source, "moq", default)
            self.assertEqual((packages[-1] / "index.d.ts").read_text(encoding="utf-8"),
                             'export { load, unload } from "@moq/moq-ffi/index";\n'
                             'export { muxRead } from "@moq/moq-ffi/index";\n'
                             'export * as Café from "@moq/moq-ffi/Café";\n')
            manifests = {p.name: json.loads((p / "package.json").read_text()) for p in packages}
            self.assertEqual(sorted(manifests), ["moq-mux", "moq-net"])
            for manifest in manifests.values():
                self.assertEqual(manifest["dependencies"], {"@moq/moq-ffi": "0.4.12"})
                self.assertEqual(manifest["peerDependencies"], {"@rust2/std": "^0.1.1"})
            # The aggregate alone holds each module, which it exports by name.
            for path in [npm, *packages]:
                held = sorted(p.name for p in path.glob("*.wasm"))
                self.assertEqual(held, ["moq.default.wasm", "moq.wasm"] if path == npm else [], path)
            aggregate = json.loads((npm / "package.json").read_text())
            self.assertEqual(aggregate["exports"]["./moq.default.wasm"], "./moq.default.wasm")
            self.assertEqual(aggregate["exports"]["./moq.wasm"], "./moq.wasm")
            self.assertEqual(aggregate["exports"]["."]["default"], "./index-all.js")
            # Only the entrypoints, which register their module, have side effects.
            self.assertEqual({p: m["sideEffects"] for p, m in [("aggregate", aggregate), *manifests.items()]},
                             {"aggregate": ["./index-all.js"], "moq-net": ["./index.js"], "moq-mux": ["./index.js"]})
            self.assertIn("muxRead", (root / "out/packages/moq-mux/index.js").read_text(encoding="utf-8"))

            modules = root / "node_modules/@moq"
            modules.mkdir(parents=True)
            for path in [npm, *packages]:
                name = json.loads((path / "package.json").read_text())["name"].split("/")[1]
                shutil.copytree(path, modules / name)
            result = package.output("node", "--input-type=module", "-e", """
                import make from "@moq/moq-ffi/Session";
                import fallback from "@moq/moq-ffi";
                console.log(make(), fallback());
            """, cwd=root)
            self.assertEqual(result.split(), ["42", "7"])
            # A page takes the default module until an entrypoint needing the full one is imported.
            page = """
                const node = globalThis.process;
                Object.defineProperty(globalThis, "process", { value: undefined, configurable: true });
                const { selected } = await import("@moq/moq-ffi/module-select");
                await import("@moq/moq-net");
                const reduced = selected().href;
                await import(%s);
                const full = selected().href;
                Object.defineProperty(globalThis, "process", { value: node });
                console.log(reduced.split("/").pop(), full.split("/").pop());
            """
            for imported, expected in [('"@moq/moq-mux"', "moq.wasm"), ('"@moq/moq-ffi"', "moq.wasm"),
                                       ('"@moq/moq-net"', "moq.default.wasm")]:
                result = package.output("node", "--input-type=module", "-e", page % imported, cwd=root)
                self.assertEqual(result.split(), ["moq.default.wasm", expected], imported)
            # Node reads the installed full module, which a binding imported later may need.
            result = package.output("node", "--input-type=module", "-e", """
                import "@moq/moq-net";
                import { selected } from "@moq/moq-ffi/module-select";
                console.log(selected().href);
            """, cwd=root)
            self.assertTrue(result.strip().endswith("/node_modules/@moq/moq-ffi/moq.wasm"), result)
            # A Node bundle keeps the module its entrypoints registered, both shipped without the
            # package and beside a different release of it, whose module is not this binding's.
            with tempfile.TemporaryDirectory() as tmp:
                bundle = Path(tmp)
                selection = bundle / "selection.mjs"
                shutil.copy(modules / "moq-ffi/module-select.js", selection)
                check = f"""
                    const {{ register, selected }} = await import({json.dumps(selection.as_uri())});
                    register(new URL("file:///reduced.wasm"), false);
                    console.log(selected().href);
                """
                self.assertEqual(package.output("node", "--input-type=module", "-e", check, cwd=bundle).strip(),
                                 "file:///reduced.wasm")
                other = bundle / "node_modules/@moq/moq-ffi"
                shutil.copytree(modules / "moq-ffi", other)
                (other / "package.json").write_text((other / "package.json").read_text().replace("0.4.12", "0.4.11"))
                self.assertEqual(package.output("node", "--input-type=module", "-e", check, cwd=bundle).strip(),
                                 "file:///reduced.wasm")

    def test_npm_layout(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "LICENSE-MIT").write_text("MIT\n")
            web = web_export(root / "export")
            npm = package.web_package(info(root), web, root / "export/moq.wasm", "moq", root / "out")
            self.assertEqual(sorted(p.name for p in npm.iterdir()), [
                "LICENSE-MIT", "Session.d.ts", "Session.js", "glue.d.ts", "glue.js", "index.d.ts", "index.js",
                "moq.wasm", "package.json", "rt.d.ts", "rt.js"])
            manifest = package.json.loads((npm / "package.json").read_text())
            self.assertEqual(list(manifest)[:6], ["name", "version", "description", "license", "repository", "type"])
            self.assertEqual(manifest["name"], "@moq/moq-ffi")
            self.assertEqual(manifest["description"], "Media over QUIC, bindings")
            self.assertEqual(manifest["repository"], {"type": "git", "url": "git+https://github.com/moq-dev/moq"})
            self.assertEqual(manifest["exports"]["."]["types"], "./index.d.ts")
            self.assertIn("LICENSE-MIT", manifest["files"])
            self.assertEqual(manifest["peerDependencies"], {"@rust2/std": "^0.1.1"})
            self.assertNotIn("dependencies", manifest)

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

    def test_packs_a_license_file_by_its_own_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "terms.txt").write_text("Terms\n")
            web = web_export(root / "export")
            unlicensed = info(root, license=None, license_file="terms.txt")
            npm = package.web_package(unlicensed, web, root / "export/moq.wasm", "moq", root / "out")
            self.assertEqual((npm / "terms.txt").read_text(), "Terms\n")
            self.assertIn("terms.txt", package.json.loads((npm / "package.json").read_text())["files"])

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

    def test_names_it_can_spell(self):
        self.assertEqual(package.package_name(info("/src"), "moq"), "@moq/moq-ffi")
        self.assertEqual(package.package_name(info("/src", name="moq_ffi"), "m.dev"), "@m.dev/moq_ffi")
        for scope in ("Moq", "_moq", ".moq", "moq dev", "moq/dev", "m" * 206):
            with self.assertRaises(SystemExit):
                package.package_name(info("/src"), scope)
        with self.assertRaises(SystemExit):
            package.package_name(info("/src", name="Moq-ffi"), "moq")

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
