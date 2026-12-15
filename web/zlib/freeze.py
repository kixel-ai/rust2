"""Hold both backends and the private core's dependency resolution to one public version."""

from pathlib import Path
import os
import re
import subprocess
import sys
import tomllib

CRATE = Path("web/zlib")
MANIFEST = CRATE / "Cargo.toml"
LOCK = CRATE / "wasm/Cargo.lock"
ASSET = CRATE / "src/web/zlib.wasm.b64"


def git(*args):
    return subprocess.check_output(["git", *args])


def version(data):
    package = tomllib.loads(data.decode())["package"]
    text = package["version"]
    if package["name"] != "rust2-zlib" or not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", text):
        raise ValueError(f"invalid rust2-zlib package in {MANIFEST}")
    return tuple(map(int, text.split(".")))


def inherited(data):
    workspace = tomllib.loads(data.decode())["workspace"]
    return (workspace.get("lints"), [workspace["package"][k] for k in ("edition", "license", "repository")],
            [workspace["dependencies"][k] for k in ("wasm-bindgen", "zlib-rs")])


def freeze(ref):
    def show(path):
        return git("show", f"{ref}:{path.as_posix()}")

    current = version(MANIFEST.read_bytes())
    LOCK.read_bytes()  # Required even on the first cut.
    if not git("ls-tree", ref, "--", MANIFEST):
        return
    held = version(show(MANIFEST))
    if current > held:
        return
    if current < held:
        raise ValueError(f"rust2-zlib is older than {ref}")

    # The public include list ships src and README. Compare the generated file's
    # inputs instead of depending on whether a previous test left a copy behind.
    paths = [MANIFEST, CRATE / "README.md", CRATE / "src", CRATE / "wasm"]
    released = {Path(p.decode()) for p in git("ls-tree", "-rz", "--name-only", ref, "--", *paths).split(b"\0") if p}
    local = set(paths[:2])
    for directory in paths[2:]:
        for base, dirs, files in os.walk(directory):
            if Path(base) == CRATE / "wasm" and "target" in dirs:
                dirs.remove("target")
            local.update(Path(base) / f for f in files)
    local.discard(ASSET)
    changed = released ^ local
    changed.update(p for p in released & local if show(p) != p.read_bytes())
    root = Path("Cargo.toml")
    if inherited(show(root)) != inherited(root.read_bytes()):
        changed.add(root)
    if changed:
        raise ValueError(f"bump rust2-zlib in {MANIFEST}: changed since {ref}: {', '.join(map(str, sorted(changed)))}")


if __name__ == "__main__":
    freeze(sys.argv[1])
