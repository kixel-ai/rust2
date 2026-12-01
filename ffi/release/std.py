"""Check rust2-std, the runtime every export's glue depends on, against what crates.io holds.

Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
ABI. It refuses a version crates.io holds with other contents, and a new version of an ABI
number whose `abi.txt` differs from the one crates.io holds for that number. Else it prints
`new`, a version the release workflow publishes, or `published`.
"""

import gzip
import io
import json
from pathlib import Path
import sys
import tarfile
import tomllib
import urllib.error
import urllib.request

CRATE = Path(__file__).resolve().parent.parent / "runtime" / "std"
NAME = "rust2-std"
# What cargo writes into a package beside the crate's own files: a normalized manifest, whose
# text depends on cargo's version, a lockfile, which depends on when it resolved, and the
# commit it packaged.
GENERATED = {"Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"}


def fetch(url):
    """The body at `url`, or None if it is not found."""
    request = urllib.request.Request(url, headers={"User-Agent": "rust2-std-release"})
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            return response.read()
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise


def published():
    """Each version crates.io holds, yanked or not, from its sparse index."""
    index = fetch(f"https://index.crates.io/{NAME[:2]}/{NAME[2:4]}/{NAME}")
    if index is None:
        return []
    return [json.loads(line)["vers"] for line in index.decode().splitlines() if line]


def files(version):
    """The files of crates.io's `version`, by path, as `local` names them."""
    body = fetch(f"https://static.crates.io/crates/{NAME}/{NAME}-{version}.crate")
    if body is None:
        raise SystemExit(f"crates.io lists {NAME} {version} but serves no .crate for it")
    out = {}
    with tarfile.open(fileobj=io.BytesIO(gzip.decompress(body))) as tar:
        for member in tar.getmembers():
            if not member.isfile():
                continue
            path = member.name.split("/", 1)[1]
            if path in GENERATED:
                continue
            out["Cargo.toml" if path == "Cargo.toml.orig" else path] = tar.extractfile(member).read()
    return out


def local():
    """The files cargo packages from the checkout, by path."""
    return {p.relative_to(CRATE).as_posix(): p.read_bytes()
            for p in sorted(CRATE.rglob("*")) if p.is_file() and not p.name.startswith(".")}


def abi(version):
    """The ABI number of `version`, its minor version under 0."""
    major, minor = version.split(".")[:2]
    if major != "0":
        raise SystemExit(f"{NAME} {version} is not 0.<ABI>.<patch>, which every version is until 1.0 is chosen")
    return minor


def check():
    """`new` if crates.io lacks the checkout's version, which may publish, or `published` if it
    holds it with the same contents; else exit with why neither holds."""
    version = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    number = abi(version)
    ours = local()
    versions = published()
    if version in versions:
        theirs = files(version)
        if theirs != ours:
            changed = sorted(p for p in ours.keys() | theirs.keys() if ours.get(p) != theirs.get(p))
            raise SystemExit(f"crates.io holds {NAME} {version} with other contents ({', '.join(changed)}): "
                             f"bump its version in {CRATE / 'Cargo.toml'}")
        return "published"
    line = [v for v in versions if abi(v) == number]
    if line:
        newest = max(line, key=lambda v: tuple(int(p) for p in v.split("-")[0].split(".")))
        if files(newest).get("abi.txt") != ours["abi.txt"]:
            raise SystemExit(f"{NAME} {version} changes abi.txt from {newest}'s, which shares its ABI {number}: "
                             f"bump ABI in lib.rs and the minor version in {CRATE / 'Cargo.toml'}")
    return "new"


if __name__ == "__main__":
    print(check())
