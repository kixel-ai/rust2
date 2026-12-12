"""std.py's verdicts on the checkout's rust2-std against what crates.io holds, with crates.io stubbed."""

import gzip
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest
import urllib.error

HERE = Path(__file__).resolve().parent
RUNTIME = HERE.parent / "std"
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
        # The Rust API each new patch is checked against, by its baseline's lib.rs and holder.
        self.checked = []
        for name in ("api", "at", "released"):
            self.addCleanup(setattr, std, name, getattr(std, name))
        std.api = lambda baseline, holder: self.checked.append((baseline["lib.rs"], holder))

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

    def release(self, version, abi=b"abi 2\n"):
        """Stub git ref `release` holding `version` with `abi`, or holding no crate if None."""
        files = {"Cargo.toml": MANIFEST.format(version).encode(), "abi.txt": abi,
                 "lib.rs": f"// {version}\n".encode()} if version else {}
        std.at = lambda ref, name: files.get(name) if ref == "release" else self.fail(ref)
        std.released = lambda ref: files if ref == "release" else self.fail(ref)

    def test_release_freezes_abi_within_its_number(self):
        # main changes an ABI release holds only through a new minor version.
        self.release("0.2.0")
        self.write("0.2.1", abi=b"abi 2\n", lib=b"// changed\n")
        std.frozen("release")
        self.write("0.2.1", abi=b"abi 2\nchanged\n")
        with self.assertRaisesRegex(SystemExit, r"changes abi.txt from 0.2.0's, which release holds within ABI 2"):
            std.frozen("release")
        self.write("0.3.0", abi=b"abi 3\n")
        std.frozen("release")

    def test_release_checks_a_newer_patchs_api_against_its_crate(self):
        self.release("0.2.0")
        self.write("0.2.1", abi=b"abi 2\n")
        std.frozen("release")
        self.assertEqual(self.checked, [(b"// 0.2.0\n", "release")])

    def test_release_checks_no_api_under_its_version_or_on_another_line(self):
        # sh/frozen.py holds the crate under release's version to release's bytes.
        self.release("0.2.0")
        self.write("0.2.0", abi=b"abi 2\n")
        std.frozen("release")
        self.write("0.3.0", abi=b"abi 3\n")
        std.frozen("release")
        self.assertEqual(self.checked, [])

    def test_release_without_the_crate_freezes_nothing(self):
        self.release(None)
        self.write("0.2.0", abi=b"abi 2\nchanged\n")
        std.frozen("release")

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


class Released(unittest.TestCase):
    """`released` on a scratch repository, whose working tree differs from its commit."""

    def test_released_files_are_the_committed_packaged_ones(self):
        dir = tempfile.TemporaryDirectory()
        self.addCleanup(dir.cleanup)
        for name in ("REPO", "CRATE"):
            self.addCleanup(setattr, std, name, getattr(std, name))
        std.REPO = Path(dir.name)
        std.CRATE = std.REPO / "ffi" / "std"
        files = {"Cargo.toml": b"[package]\n", "abi.txt": b"abi 2\n", "src/lib.rs": b"// lib\n",
                 ".hidden": b"x\n", "Cargo.lock": b"# resolved\n"}
        for path, body in files.items():
            (std.CRATE / path).parent.mkdir(parents=True, exist_ok=True)
            (std.CRATE / path).write_bytes(body)
        (std.REPO / "other.txt").write_bytes(b"not the crate\n")

        def git(*args):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false",
                            "-c", "core.hooksPath=", *args], cwd=std.REPO,
                           check=True, capture_output=True)
        git("init", "-q")
        git("add", "-A")
        git("commit", "-q", "-m", "crate")
        (std.CRATE / "abi.txt").write_bytes(b"abi 2\nregenerated\n")
        self.assertEqual(std.released("HEAD"), {"Cargo.toml": b"[package]\n", "abi.txt": b"abi 2\n",
                                                "src/lib.rs": b"// lib\n"})

    def test_a_moved_crate_is_released_where_the_ref_held_it(self):
        dir = tempfile.TemporaryDirectory()
        self.addCleanup(dir.cleanup)
        for name in ("REPO", "CRATE"):
            self.addCleanup(setattr, std, name, getattr(std, name))
        std.REPO = Path(dir.name)
        old = std.REPO / "ffi" / "runtime" / "std"
        old.mkdir(parents=True)
        (old / "Cargo.toml").write_bytes(b'[package]\nname = "rust2-std"\n')
        (old / "abi.txt").write_bytes(b"abi 2\n")
        (std.REPO / "Cargo.toml").write_bytes(b'[package]\nname = "other"\n')

        def git(*args):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false",
                            "-c", "core.hooksPath=", *args], cwd=std.REPO,
                           check=True, capture_output=True)
        git("init", "-q")
        git("add", "-A")
        git("commit", "-q", "-m", "crate")
        git("mv", "ffi/runtime/std", "ffi/std")
        std.CRATE = std.REPO / "ffi" / "std"
        self.assertEqual(std.released("HEAD"), {"Cargo.toml": b'[package]\nname = "rust2-std"\n', "abi.txt": b"abi 2\n"})
        self.assertEqual(std.at("HEAD", "abi.txt"), b"abi 2\n")


class Api(unittest.TestCase):
    """`api` with the real cargo-semver-checks, on a copy of the checkout's crate against itself."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        for name in ("REPO", "CRATE"):
            self.addCleanup(setattr, std, name, getattr(std, name))
        std.CRATE = RUNTIME
        self.baseline = std.local()
        # A copy of the checkout's crate in a repository of its own, a member of its workspace.
        std.CRATE = std.materialize(self.baseline, self.dir.name)
        std.REPO = Path(self.dir.name)
        targets = std.TARGETS
        self.addCleanup(setattr, std, "TARGETS", targets)

    def test_same_api_passes_on_every_target(self):
        # Every target and feature set builds, so `frozen` never fails for want of one.
        std.api(self.baseline, "release")

    def test_dropped_feature_needs_an_abi(self):
        manifest = std.CRATE / "Cargo.toml"
        source = manifest.read_text(encoding="utf-8")
        self.assertIn("\nweb = []\n", source)
        manifest.write_text(source.replace("\nweb = []\n", "\n"), encoding="utf-8")
        with self.assertRaisesRegex(SystemExit, r"drops the features web of the one release holds.*bump ABI"):
            std.api(self.baseline, "release")

    def test_rust_only_break_needs_an_abi(self):
        # The host's target alone, without features: the others differ only in cfg.
        host = subprocess.run(["rustc", "-vV"], cwd=RUNTIME, capture_output=True, text=True, check=True)
        host = next(line.split(": ")[1] for line in host.stdout.splitlines() if line.startswith("host: "))
        std.TARGETS = [(host, "")]
        # `Status::message` crosses no C ABI, so abi.txt keeps, but Rust callers of it break.
        # The crate's own calls still compile, so rustdoc builds and the lint is what fails.
        lib = std.CRATE / "lib.rs"
        old = "pub fn message(self) -> &'static str {"
        source = lib.read_text(encoding="utf-8")
        self.assertIn(old, source)
        lib.write_text(source.replace(old, "pub(crate) fn message(self) -> &'static str {"), encoding="utf-8")
        with self.assertRaisesRegex(SystemExit, r"(?s)breaks the one release holds.*bump ABI.*"
                                    r"inherent_method_missing.*Status::message"):
            std.api(self.baseline, "release")

if __name__ == "__main__":
    unittest.main()
