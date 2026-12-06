"""Check rust2-std, the runtime every export's glue depends on, against what crates.io holds.

Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
ABI. It refuses a version crates.io holds with other contents, and a new version of an ABI
number whose `abi.txt` differs from the newest crates.io holds for that number or whose Rust
API breaks that version's, as `cargo-semver-checks` finds; main may change all three while
crates.io lacks them, as the release workflow publishes only when dispatched. Given
a git BASE, as `just ci` passes the merge base, it also refuses a version older than BASE's.
Else it prints `new`, a version the release workflow publishes, or `published`.
"""

import gzip
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.error
import urllib.request

CRATE = Path(__file__).resolve().parent.parent / "runtime" / "std"
NAME = "rust2-std"
# What cargo writes into a package beside the crate's own files: a normalized manifest, whose
# text depends on cargo's version, a lockfile, which depends on when it resolved, and the
# commit it packaged.
GENERATED = {"Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"}
# A target of each class of `cfg` rust2-std's public items differ by, Unix (Linux, macOS,
# Android), WASI, and neither (Windows), with each feature set an export's glue may build it
# with there: `web` builds only for wasm32-wasip1, and `node` only for a 64-bit target. None,
# each alone, and `dart,node` together, as moq's export builds it, so a split of an item between
# the two that builds alone but clashes together fails too.
TARGETS = [
    (target, features)
    for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc")
    for features in ("", "dart", "node", "dart,node")
] + [("wasm32-wasip1", "web")]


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


def version_at(base):
    """The version the crate's manifest named at git ref `base`, or None if it had none then."""
    repo = Path(__file__).resolve().parent.parent.parent
    manifest = (CRATE / "Cargo.toml").relative_to(repo).as_posix()

    def git(*args):
        return subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True).stdout

    if not git("ls-tree", base, "--", manifest):
        return None
    return version_of(git("show", f"{base}:{manifest}"))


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


def api(baseline):
    """Exit if the checkout's Rust API breaks that of the crate whose files, by path, are
    `baseline`, on any of TARGETS: Cargo takes a new patch as compatible, so a break bumps the
    ABI, and `--release-type minor` fails only lints needing an incompatible release."""
    with tempfile.TemporaryDirectory() as root:
        for path, body in baseline.items():
            (Path(root) / path).parent.mkdir(parents=True, exist_ok=True)
            (Path(root) / path).write_bytes(body)
        for target, features in TARGETS:
            # From the crate's directory, so rustup builds with its own toolchain's rustdoc.
            command = ["cargo", "semver-checks", "check-release", "--manifest-path", str(CRATE / "Cargo.toml"),
                       "--baseline-root", root, "--release-type", "minor", "--only-explicit-features",
                       "--features", features, "--target", target, "--color", "never"]
            result = subprocess.run(command, cwd=CRATE, capture_output=True, text=True)
            output = f"{result.stdout}{result.stderr}"
            # A failed lint prints a `--- failure <id>: <name> ---` block; anything else that
            # fails, such as a missing tool or target, is no break and calls for no ABI.
            if result.returncode and "--- failure " in result.stdout:
                raise SystemExit(f"{NAME}'s Rust API on {target} with features [{features}] breaks the "
                                 f"one crates.io holds on its ABI line: bump ABI in lib.rs and the minor "
                                 f"version in {CRATE / 'Cargo.toml'}\n{output}")
            if result.returncode:
                raise SystemExit(f"cargo-semver-checks failed on {target} with features [{features}] "
                                 f"(`nix develop` provides it and each target's std):\n{output}")


def check(base=None):
    """`new` if crates.io lacks the checkout's version, which may publish, or `published` if it
    holds it with the same contents; else exit with why neither holds."""
    version = version_of((CRATE / "Cargo.toml").read_bytes())
    current = parts(version)
    number, _ = current
    ours = local()
    if base:
        before = version_at(base)
        if before is not None and current < parts(before):
            raise SystemExit(f"{NAME} {version} is older than {before} at {base}")
    versions = map(parts, published())
    latest = max((v for v in versions if v[0] == number), default=None)
    if latest is None:
        return "new"
    newest = f"0.{latest[0]}.{latest[1]}"
    if current < latest:
        raise SystemExit(f"{NAME} {version} is older than {newest} on crates.io")
    if current == latest:
        theirs = files(version)
        if theirs != ours:
            changed = sorted(p for p in ours.keys() | theirs.keys() if ours.get(p) != theirs.get(p))
            raise SystemExit(f"crates.io holds {NAME} {version} with other contents ({', '.join(changed)}): "
                             f"bump its version in {CRATE / 'Cargo.toml'}")
        return "published"
    theirs = files(newest)
    if theirs.get("abi.txt") != ours["abi.txt"]:
        raise SystemExit(f"{NAME} {version} changes abi.txt from {newest}'s, which shares its ABI {number}: "
                         f"bump ABI in lib.rs and the minor version in {CRATE / 'Cargo.toml'}")
    api(theirs)
    return "new"


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: std.py [BASE]")
    print(check(sys.argv[1] if len(sys.argv) > 1 else None))
