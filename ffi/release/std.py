"""Check rust2-std, the runtime every export's glue depends on, against what crates.io holds.

Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
ABI. It refuses a version crates.io holds with other contents, and a new version of an ABI
number whose `abi.txt` differs from the one crates.io holds for that number. Else it prints
`new`, a version the release workflow publishes, even one below the newest of its ABI number,
which a re-run of a cancelled release recovers, or `published`.

`just ci` freezes what the release branch holds from git alone: `rust2-pack-std crate` (ffi/pack)
the crate's `abi.txt` and Rust API, and sh/frozen.py its files.
"""

import gzip
import io
import json
from pathlib import Path, PurePosixPath
import re
import sys
import tarfile
import tomllib
import urllib.error
import urllib.request

REPO = Path(__file__).resolve().parent.parent.parent
CRATE = REPO / "ffi" / "std"
NAME = "rust2-std"
# What cargo writes into a package beside the crate's own files: a normalized manifest, whose
# text depends on cargo's version, a lockfile, which depends on when it resolved, and the
# commit it packaged.
GENERATED = {"Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"}


def ours(relative):
    """Whether the checkout's file at `relative`, a POSIX path, is one the crate packages as
    written: not hidden, not the workspace's lockfile, which cargo regenerates into the package,
    and not its build output."""
    parts = PurePosixPath(relative).parts
    return not parts[-1].startswith(".") and relative != "Cargo.lock" and parts[0] != "target"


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
    files = ((p.relative_to(CRATE).as_posix(), p) for p in sorted(CRATE.rglob("*")) if p.is_file())
    return {relative: p.read_bytes() for relative, p in files if ours(relative)}


def version_of(manifest):
    """The version a manifest's bytes name."""
    return tomllib.loads(manifest.decode("utf-8"))["package"]["version"]


def parts(version):
    """The numeric ABI and patch in a canonical 0.<u64>.<u64> version."""
    match = re.fullmatch(r"0\.(0|[1-9][0-9]{0,19})\.(0|[1-9][0-9]{0,19})", version)
    if match:
        numbers = tuple(map(int, match.groups()))
        if max(numbers) < 2**64:
            return numbers
    raise SystemExit(f"{NAME} {version} is not 0.<ABI>.<patch> with unsigned 64-bit components")


def check():
    """`new` if crates.io lacks the checkout's version, which may publish, or `published` if it
    holds it with the same contents; else exit with why neither holds. A version below the
    newest of its ABI number that crates.io lacks, a patch a cancelled run skipped, is `new` too,
    as long as its `abi.txt` is the line's; sh/frozen.py and the cut refuse a version older than
    `release`'s, so a release commit never lowers the version."""
    version = version_of((CRATE / "Cargo.toml").read_bytes())
    current = parts(version)
    number, _ = current
    ours = local()
    listed = published()
    latest = max((v for v in map(parts, listed) if v[0] == number), default=None)
    if latest is None:
        return "new"
    if version in listed:
        theirs = files(version)
        if theirs != ours:
            changed = sorted(p for p in ours.keys() | theirs.keys() if ours.get(p) != theirs.get(p))
            raise SystemExit(f"crates.io holds {NAME} {version} with other contents ({', '.join(changed)}): "
                             f"bump its version in {CRATE / 'Cargo.toml'}")
        return "published"
    newest = f"0.{latest[0]}.{latest[1]}"
    if files(newest).get("abi.txt") != ours["abi.txt"]:
        raise SystemExit(f"{NAME} {version} changes abi.txt from {newest}'s, which shares its ABI {number}: "
                         f"bump ABI in lib.rs and the minor version in {CRATE / 'Cargo.toml'}")
    return "new"


if __name__ == "__main__":
    if len(sys.argv) != 1:
        raise SystemExit("usage: std.py")
    print(check())
