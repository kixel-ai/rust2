#!/usr/bin/env python3
"""Refuse a change to a published crate under the version a git ref, `release`, already holds.

usage: sh/frozen.py REF CRATE...

Each CRATE is a crate's directory from the repository root, such as `ffi/std`. Its version must not
be older than REF's, and while it equals REF's, the files `cargo package --list` packages from
the checkout must match those it packages from REF's tree, byte for byte: a change to what a
release ships needs its next version. A crate is known by its package's name, so one REF holds
at another path, as before a move, compares with that; a crate REF lacks is new. REF must name a
commit, as a missing `release` would otherwise pass every version as unreleased.
"""

import io
import posixpath
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
# What cargo writes into a package beside the crate's own files: a normalized manifest, whose
# text depends on cargo's version, a lockfile, which depends on when it resolved, and the commit
# it packaged. `Cargo.toml.orig` is the manifest as written.
GENERATED = {"Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"}


def git(*args):
    """git's output in bytes, failing with its error."""
    result = subprocess.run(["git", *args], cwd=ROOT, capture_output=True)
    if result.returncode:
        raise SystemExit(f"error: git {' '.join(args)}: {result.stderr.decode().strip()}")
    return result.stdout


def version(name, manifest):
    """The MAJOR.MINOR.PATCH numbers of the version a manifest's text names."""
    text = tomllib.loads(manifest)["package"]["version"]
    match = re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", text)
    if match is None:
        raise SystemExit(f"error: {name} {text} is not MAJOR.MINOR.PATCH")
    return text, tuple(map(int, match.groups()))


def packaged(directory):
    """The files cargo packages from the crate at `directory`, by POSIX path, with their bytes."""
    listed = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--locked", "--quiet"], cwd=directory,
                            capture_output=True, text=True)
    if listed.returncode:
        raise SystemExit(f"error: cargo package --list in {directory}:\n{listed.stderr}")
    files = {}
    for line in listed.stdout.splitlines():
        path = PurePosixPath(*Path(line).parts).as_posix()
        if path in GENERATED:
            continue
        path = "Cargo.toml" if path == "Cargo.toml.orig" else path
        files[path] = (directory / path).read_bytes()
    return files


def located(ref, crate, name):
    """The directory of the crate named `name` in REF: `crate`'s own, or where REF held it before
    a move; None if REF lacks it."""
    if git("ls-tree", ref, "--", f"{crate}/Cargo.toml"):
        return crate
    # Attributes from REF too, so the lookup reads nothing of the checkout.
    listed = subprocess.run(["git", f"--attr-source={ref}", "grep", "-l", "-E", f'^name = "{re.escape(name)}"$',
                             ref, "--", "*Cargo.toml"], cwd=ROOT, capture_output=True, text=True)
    if listed.returncode not in (0, 1):
        raise SystemExit(f"error: git grep: {listed.stderr.strip()}")
    held = [line.split(":", 1)[1] for line in listed.stdout.splitlines()
            if tomllib.loads(git("show", line).decode()).get("package", {}).get("name") == name]
    if len(held) > 1:
        raise SystemExit(f"error: {ref} holds {name} at {', '.join(held)}")
    return posixpath.dirname(held[0]) if held else None


def check(ref, crate):
    """Fail if the checkout's `crate` changes what REF's packages under REF's version."""
    manifest = f"{crate}/Cargo.toml"
    text = (ROOT / manifest).read_text(encoding="utf-8")
    ours, numbers = version(crate, text)
    theirs_dir = located(ref, crate, tomllib.loads(text)["package"]["name"])
    if theirs_dir is None:
        return
    theirs, before = version(crate, git("show", f"{ref}:{theirs_dir}/Cargo.toml").decode())
    if numbers < before:
        raise SystemExit(f"error: {crate} {ours} is older than the {theirs} {ref} holds")
    if numbers > before:
        return
    with tempfile.TemporaryDirectory() as tmp:
        # With what the crate's symlinks name, such as rust2-std's licenses at the root.
        links = [line.split("\t", 1)[1] for line in git("ls-tree", "-r", ref, "--", theirs_dir).decode().splitlines()
                 if line.startswith("120000 ")]
        targets = {posixpath.normpath(posixpath.join(posixpath.dirname(link), git("show", f"{ref}:{link}").decode()))
                   for link in links}
        archive = git("archive", "--format=tar", ref, "--", theirs_dir, *sorted(targets))
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            tar.extractall(tmp, filter="data")
        # A workspace of the crate alone where the repository's stood, for a member, which
        # inherits nothing from it but may name it: a crate with a workspace of its own ignores it.
        (Path(tmp) / "Cargo.toml").write_text(f'[workspace]\nmembers = ["{theirs_dir}"]\nresolver = "3"\n')
        released = packaged(Path(tmp) / theirs_dir)
    current = packaged(ROOT / crate)
    changed = sorted(p for p in current.keys() | released.keys() if current.get(p) != released.get(p))
    if changed:
        raise SystemExit(f"error: {crate} changes {', '.join(changed)} under {ours}, the version {ref} holds: "
                         f"bump its version in {manifest}")


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__.split("\n\n")[1])
    ref, crates = sys.argv[1], sys.argv[2:]
    if subprocess.run(["git", "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}"], cwd=ROOT,
                      capture_output=True).returncode:
        raise SystemExit(f"error: {ref} names no commit")
    for crate in crates:
        check(ref, crate)


if __name__ == "__main__":
    main()
