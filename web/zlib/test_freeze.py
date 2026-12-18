"""Exercise the release freeze against a local release commit."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

FREEZE = Path(__file__).with_name("freeze.py").resolve()


class Freeze(unittest.TestCase):
    def test_both_backends_share_the_public_version(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            crate = root / "web/zlib"

            def run(*args, check=True):
                return subprocess.run(args, cwd=root, check=check, capture_output=True, text=True)

            def freeze(**kwargs):
                return run(sys.executable, "-I", FREEZE, "HEAD", **kwargs)

            run("git", "init", "-q")
            run("git", "config", "core.autocrlf", "false")
            (root / "Cargo.toml").write_text("""[workspace.package]
edition="2024"
license="MIT"
repository="repo"
[workspace.dependencies]
wasm-bindgen="0.2"
zlib-rs="0.6"
""")
            manifest = crate / "Cargo.toml"
            for path in ["README.md", "src/lib.rs", "wasm/src/lib.rs", "wasm/Cargo.toml", "wasm/Cargo.lock"]:
                file = crate / path
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_bytes(b"original")
            manifest.write_bytes(b'[package]\nname="rust2-zlib"\nversion="0.1.0"')
            run("git", "add", ".")
            run("git", "-c", "user.name=test", "-c", "user.email=test@example.org", "commit", "-qm", "release")
            freeze()
            for path in ["src/lib.rs", "wasm/src/lib.rs", "wasm/Cargo.toml", "wasm/Cargo.lock"]:
                with self.subTest(path=path):
                    file = crate / path
                    file.write_bytes(b"original\n")
                    result = freeze(check=False)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(str(file.relative_to(root)), result.stderr)
                    file.write_bytes(b"original")
            (crate / "wasm/Cargo.lock").write_bytes(b"new")
            manifest.write_bytes(manifest.read_bytes().replace(b"0.1.0", b"0.1.1"))
            freeze()


if __name__ == "__main__":
    unittest.main()
