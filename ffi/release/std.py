"""Check rust2-std, the runtime every export's glue depends on, against what crates.io holds.

Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
ABI. It refuses a version crates.io holds with other contents, and a new version of an ABI
number whose `abi.txt` differs from the one crates.io holds for that number. Else it prints
`new`, a version the release workflow publishes, even one below the newest of its ABI number,
which a re-run of a cancelled release recovers, or `published`.

With `--release REF`, as `just ci` passes `origin/release`, it asks no registry: it refuses an
`abi.txt` other than REF's within the ABI number REF's version holds, and a newer patch on that
line whose Rust API breaks REF's crate, as `cargo-semver-checks` finds. sh/frozen.py refuses the
rest, any change to the packaged crate under REF's version and a version older than REF's.
"""

import concurrent.futures
import gzip
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import tempfile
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
# A target of each class of `cfg` rust2-std's public items differ by, Unix (Linux, macOS,
# Android), WASI, and neither (Windows), with each feature set an export's glue may build it
# with there: `web` builds only for wasm32-wasip1, and `node` only for a 64-bit target.
TARGETS = [
    (target, features)
    for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc")
    for features in ("", "node")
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


def released(ref):
    """The files the crate packages as written at git ref `ref`, by path, as `local` names them."""
    prefix = held(ref) + "/"
    listing = subprocess.run(["git", "ls-tree", "-r", "--name-only", ref, "--", prefix], cwd=REPO,
                             capture_output=True, text=True, check=True).stdout
    names = (path.removeprefix(prefix) for path in listing.splitlines())
    return {name: at(ref, name) for name in names if ours(name)}


def git(*args):
    """git's output in bytes, run in the repository, failing with its error."""
    result = subprocess.run(["git", *args], cwd=REPO, capture_output=True)
    if result.returncode:
        raise SystemExit(f"git {' '.join(args)}: {result.stderr.decode().strip()}")
    return result.stdout


def held(ref):
    """The crate's directory at git ref `ref`, relative to the repository: the checkout's, or,
    known by its name, where `ref` held it before a move; the checkout's if `ref` lacks it."""
    path = CRATE.relative_to(REPO).as_posix()
    if git("ls-tree", ref, "--", f"{path}/Cargo.toml"):
        return path
    # Attributes from `ref` too, so the lookup reads nothing of the checkout.
    listed = subprocess.run(["git", f"--attr-source={ref}", "grep", "-l", "-E", f'^name = "{NAME}"$', ref, "--",
                             "*Cargo.toml"], cwd=REPO, capture_output=True, text=True)
    if listed.returncode not in (0, 1):
        raise SystemExit(f"git grep: {listed.stderr.strip()}")
    found = [line.split(":", 1)[1] for line in listed.stdout.splitlines()
             if tomllib.loads(git("show", line).decode()).get("package", {}).get("name") == NAME]
    if len(found) > 1:
        raise SystemExit(f"{ref} holds {NAME} at {', '.join(found)}")
    return found[0].removesuffix("/Cargo.toml") if found else path


def at(ref, name):
    """The bytes of the crate's file `name` at git ref `ref`, or None if ref lacks it; a ref that
    names no commit fails, as every version would otherwise pass as unreleased."""
    if subprocess.run(["git", "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}"], cwd=REPO,
                      capture_output=True).returncode:
        raise SystemExit(f"{ref} names no commit")
    path = f"{held(ref)}/{name}"
    if not git("ls-tree", ref, "--", path):
        return None
    return git("show", f"{ref}:{path}")


def materialize(files, root):
    """Write the crate's `files`, by path, at its place in the repository under `root`, beside a
    workspace of it alone where the repository's stands, which a member's manifest may name, and
    return its directory: a crate with a workspace of its own ignores it."""
    relative = CRATE.relative_to(REPO).as_posix()
    crate = Path(root) / relative
    for path, body in files.items():
        (crate / path).parent.mkdir(parents=True, exist_ok=True)
        (crate / path).write_bytes(body)
    (Path(root) / "Cargo.toml").write_text(f'[workspace]\nmembers = ["{relative}"]\nresolver = "3"\n')
    # A copy used as the checkout for semver checks needs the same rustdoc and target libraries.
    (Path(root) / "rust-toolchain.toml").write_bytes((REPO / "rust-toolchain.toml").read_bytes())
    return crate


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


def api(baseline, holder):
    """Exit if the checkout's Rust API breaks that of the crate whose files, by path, are
    `baseline`, which `holder` holds, on any of TARGETS: Cargo takes a new patch as compatible,
    so a break bumps the ABI, and `--release-type minor` fails only lints needing an
    incompatible release."""
    # cargo-semver-checks refuses a feature either side lacks as a usage error, not a lint.
    def features(manifest):
        return set(tomllib.loads(manifest.decode("utf-8")).get("features", {}))
    removed = features(baseline["Cargo.toml"]) - features((CRATE / "Cargo.toml").read_bytes())
    if removed:
        raise SystemExit(f"{NAME} drops the features {', '.join(sorted(removed))} of the one {holder} "
                         f"holds on its ABI line: bump ABI in lib.rs and the minor version in "
                         f"{CRATE / 'Cargo.toml'}")
    # cargo-semver-checks before 0.52, as nixpkgs and mise pin, builds under `RUSTFLAGS` ending in
    # `--cap-lints=allow`, which hides the unsupported-crate-type warnings cargo's probe of a
    # target reads, so wasm32-wasip1, which lacks `dylib` and `proc-macro`, fails to build
    # (obi1kenobi/cargo-semver-checks#1068). Cargo prefers `CARGO_ENCODED_RUSTFLAGS` over
    # `RUSTFLAGS`, so these, 0.52's own, replace them; any flags the caller set come first.
    # As cargo reads them: a set `CARGO_ENCODED_RUSTFLAGS`, empty included, wins over `RUSTFLAGS`.
    caller = os.environ.get("CARGO_ENCODED_RUSTFLAGS")
    if caller is None:
        caller = "\x1f".join(os.environ.get("RUSTFLAGS", "").split())
    env = {**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(
        flag for flag in (caller, "--cap-lints=warn", "-Awarnings") if flag)}
    with tempfile.TemporaryDirectory() as root:
        root = materialize(baseline, root)

        def check(target, features):
            # From the crate's directory, so rustup builds with its own toolchain's rustdoc.
            command = ["cargo", "semver-checks", "check-release", "--manifest-path", str(CRATE / "Cargo.toml"),
                       "--baseline-root", root, "--release-type", "minor", "--only-explicit-features",
                       "--features", features, "--target", target, "--color", "never"]
            return subprocess.run(command, cwd=CRATE, env=env, capture_output=True, text=True)

        # Each target and feature set is its own pair of rustdoc builds, so they run at once;
        # verdicts still read in TARGETS' order, so the first failure is the one reported.
        with concurrent.futures.ThreadPoolExecutor(len(TARGETS)) as pool:
            results = list(pool.map(check, *zip(*TARGETS)))
        for (target, features), result in zip(TARGETS, results):
            output = f"{result.stdout}{result.stderr}"
            # A failed lint prints a `--- failure <id>: <name> ---` block; anything else that
            # fails, such as a missing tool or target, is no break and calls for no ABI.
            if result.returncode and "--- failure " in result.stdout:
                raise SystemExit(f"{NAME}'s Rust API on {target} with features [{features}] breaks the "
                                 f"one {holder} holds on its ABI line: bump ABI in lib.rs and the minor "
                                 f"version in {CRATE / 'Cargo.toml'}\n{output}")
            if result.returncode:
                raise SystemExit(f"cargo-semver-checks failed on {target} with features [{features}] "
                                 f"(`nix develop` provides it and each target's std):\n{output}")


def frozen(release):
    """Fail if the checkout changes `abi.txt` within the ABI number of the version git ref
    `release` holds, or, as a newer patch on that line, breaks the Rust API of `release`'s crate;
    sh/frozen.py holds the crate itself to `release`'s under the same version."""
    manifest = at(release, "Cargo.toml")
    if manifest is None:
        return
    before = version_of(manifest)
    current = parts(version_of((CRATE / "Cargo.toml").read_bytes()))
    number, _ = current
    if number != parts(before)[0]:
        return
    if at(release, "abi.txt") != (CRATE / "abi.txt").read_bytes():
        raise SystemExit(f"{NAME} changes abi.txt from {before}'s, which {release} holds within ABI {number}: "
                         f"bump ABI in lib.rs and the minor version in {CRATE / 'Cargo.toml'}")
    if current > parts(before):
        api(released(release), release)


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
    if len(sys.argv) == 3 and sys.argv[1] == "--release":
        frozen(sys.argv[2])
    elif len(sys.argv) == 1:
        print(check())
    else:
        raise SystemExit("usage: std.py [--release REF]")
