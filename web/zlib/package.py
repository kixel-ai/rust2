"""Build the release archive and bind its digest and version to the build job."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tomllib

CRATE = Path("web/zlib")
ASSET = "src/web/zlib.wasm.b64"


def package(version):
    subprocess.run(["node", CRATE / "harness/build.mjs"], check=True)
    target = Path(".tmp/zlib-release")
    # Cargo flags the explicitly included, ignored asset as dirty. Require
    # every other input to come from the release checkout.
    if subprocess.check_output(["git", "status", "--porcelain"]):
        raise ValueError("package from a clean release checkout")
    subprocess.run(["cargo", "package", "--locked", "--allow-dirty", "-p", "rust2-zlib", "--target-dir", target], check=True)
    name = f"rust2-zlib-{version}"
    archive = target / "package" / f"{name}.crate"
    verify(archive, version, (CRATE / ASSET).read_bytes())
    print(f"version={version}")
    print(f"sha256={hashlib.sha256(archive.read_bytes()).hexdigest()}")
    print(f"archive={archive}")


def verify(archive, version, asset=None):
    name = f"rust2-zlib-{version}"
    with tarfile.open(archive, "r:gz") as tar:
        def read(path):
            return tar.extractfile(f"{name}/{path}").read()

        manifest = tomllib.loads(read("Cargo.toml").decode())["package"]
        if manifest["name"] != "rust2-zlib" or manifest["version"] != version:
            raise ValueError("unexpected packaged crate or version")
        if not read(ASSET) or (asset is not None and read(ASSET) != asset):
            raise ValueError("packaged WASM differs from the built core")
        commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        if json.loads(read(".cargo_vcs_info.json"))["git"]["sha1"] != commit:
            raise ValueError("archive must come from the clean release commit")


if __name__ == "__main__":
    version = tomllib.loads((CRATE / "Cargo.toml").read_text())["package"]["version"]
    match sys.argv[1:]:
        case []:
            package(version)
        case [("verify" | "publish") as action, expected, digest]:
            if version != expected:
                raise ValueError("build version differs from release checkout")
            archive = Path(f".tmp/download/rust2-zlib-{version}.crate")
            if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
                raise ValueError("archive differs from build job")
            verify(archive, version)
            if action == "publish":
                subprocess.run(["rust2-release", "publish", "--archive", archive, f"rust2-zlib@{version}"], check=True)
        case _:
            raise SystemExit("usage: package.py [verify|publish VERSION SHA256]")
