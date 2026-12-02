"""Check rust2-std, the runtime every export's glue depends on, against what crates.io holds.

Its versions are `0.<ABI>.<patch>`, so Cargo's compatible line, the 0.x minor version, is the
ABI. It refuses a version crates.io holds with other contents, and a new version of an ABI
number whose `abi.txt` differs from the one crates.io holds for that number. Given a git BASE,
as `just ci` passes the merge base, it also refuses contents changed since BASE under BASE's
version, which crates.io may not hold yet while BASE's publish runs. Else it prints `new`, a
version the release workflow publishes, or `published`.
"""

import gzip
import io
import json
from pathlib import Path, PurePosixPath
import posixpath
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


def at(base):
    """The files the crate held at git ref `base`, by path, as `local` names them, following a
    link as the checkout does; or None if it held no manifest then."""
    repo = Path(__file__).resolve().parent.parent.parent
    root = CRATE.relative_to(repo).as_posix()

    def git(*args):
        return subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True).stdout

    out = {}
    for entry in git("ls-tree", "-r", "-z", base, "--", root).split(b"\0"):
        if not entry:
            continue
        meta, path = entry.decode().split("\t", 1)
        mode, kind, _ = meta.split()
        relative = PurePosixPath(path).relative_to(root)
        if kind != "blob" or relative.name.startswith("."):
            continue
        if mode == "120000":
            path = posixpath.normpath(posixpath.join(posixpath.dirname(path), git("show", f"{base}:{path}").decode()))
        out[relative.as_posix()] = git("show", f"{base}:{path}")
    return out if "Cargo.toml" in out else None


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


def check_line(ours, theirs, version, before):
    """Compare the C layout and the npm declarations against one same-ABI release."""
    number, _ = parts(version)
    if theirs.get("abi.txt") != ours["abi.txt"]:
        raise SystemExit(f"{NAME} {version} changes abi.txt from {before}, which shares its ABI {number}: "
                         f"bump ABI in lib.rs and the minor version in {CRATE / 'Cargo.toml'}")
    previous = theirs.get("web.d.ts")
    if previous is None or previous == ours.get("web.d.ts"):
        return
    if "web.d.ts" not in ours:
        raise SystemExit(f"{NAME} {version} removes the web declarations from {before}")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "previous.d.ts").write_bytes(previous)
        script = Path(__file__).with_name("web_abi.mjs")
        probes = subprocess.run(["deno", "run", "--no-config", "--frozen", f"--lock={script.with_suffix('.lock')}",
                                 "--allow-read=previous.d.ts", str(script), "previous.d.ts"],
                                cwd=root, check=True, stdout=subprocess.PIPE).stdout
        (root / "candidate.ts").write_bytes(ours["web.d.ts"] + b"\n" + probes)
        (root / "deno.json").write_text(json.dumps({"compilerOptions": {
            "strict": True, "exactOptionalPropertyTypes": True, "lib": ["esnext", "dom"],
        }}), encoding="utf-8")
        result = subprocess.run(["deno", "check", "--config=deno.json", "--no-remote", "--no-npm", "candidate.ts"],
                                cwd=root, capture_output=True)
        if result.returncode:
            raise SystemExit(f"{NAME} {version} breaks the web declarations from {before}:\n"
                             + (result.stdout + result.stderr).decode())


def check(base=None):
    """`new` if crates.io lacks the checkout's version, which may publish, or `published` if it
    holds it with the same contents; else exit with why neither holds."""
    version = version_of((CRATE / "Cargo.toml").read_bytes())
    current = parts(version)
    number, _ = current
    ours = local()
    if base:
        theirs = at(base)
        before = version_of(theirs["Cargo.toml"]) if theirs is not None else None
        previous = parts(before) if before is not None else None
        if previous is not None and current < previous:
            raise SystemExit(f"{NAME} {version} is older than {before} at {base}")
        if before == version and theirs != ours:
            changed = sorted(p for p in ours.keys() | theirs.keys() if ours.get(p) != theirs.get(p))
            raise SystemExit(f"{NAME} changes since {base} ({', '.join(changed)}) under its version there, {version}: "
                             f"bump its version in {CRATE / 'Cargo.toml'}")
        # The base's version may still be publishing, so crates.io's line below can miss it.
        if previous is not None and previous[0] == number:
            check_line(ours, theirs, version, f"{before}'s at {base}")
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
    check_line(ours, files(newest), version, f"{newest}'s")
    return "new"


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: std.py [BASE]")
    print(check(sys.argv[1] if len(sys.argv) > 1 else None))
