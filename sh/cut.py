#!/usr/bin/env python3
"""Cut a release: open the PR promoting a main commit into release, with its version preview.

usage: sh/cut.py [--dry-run] [SHA]

SHA defaults to origin/main's tip. The preview lists each package whose version the cut
changes from what release holds: every std package in ffi/release/std.json, rust2-std, and kla.
Run from the repository root; `just cut` does.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib

STD_JSON = "ffi/release/std.json"
# Each crate the cut releases, known by its package's name wherever a ref holds it, as a move
# between release and main keeps it the same crate.
CRATES = ("rust2-std", "kla")


def git(*args, check=True):
    result = subprocess.run(["git", *args], capture_output=True, text=True)
    if check and result.returncode:
        raise SystemExit(f"error: git {' '.join(args)}: {result.stderr.strip()}")
    return result


def show(ref, path):
    """The file's text at ref, or None if ref lacks it."""
    if not git("ls-tree", ref, "--", path).stdout:
        return None
    return git("show", f"{ref}:{path}").stdout


def versions(ref):
    """Each package's version at ref, by name; a package ref lacks is absent."""
    found = {}
    text = show(ref, STD_JSON)
    if text is not None:
        found.update({f"std package {k}": v for k, v in json.loads(text).items()})
    for name in CRATES:
        # Attributes from ref too, so the lookup reads nothing of the checkout.
        listed = git(f"--attr-source={ref}", "grep", "-l", "-E", f'^name = "{name}"$', ref, "--", "*Cargo.toml",
                     check=False)
        if listed.returncode not in (0, 1):
            raise SystemExit(f"error: git grep: {listed.stderr.strip()}")
        held = [tomllib.loads(git("show", line).stdout)["package"] for line in listed.stdout.splitlines()]
        held = [package["version"] for package in held if package.get("name") == name]
        if len(held) > 1:
            raise SystemExit(f"error: {ref} holds {name} more than once")
        if held:
            found[name] = held[0]
    return found


def parse(name, version):
    match = re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", version)
    if not match:
        raise SystemExit(f"error: {name} {version} is not MAJOR.MINOR.PATCH")
    return tuple(map(int, match.groups()))


def line(numbers):
    """The semver-compatible line a version is on, as Cargo reads a caret requirement."""
    major, minor, patch = numbers
    return (major,) if major else (0, minor) if minor else (0, 0, patch)


def preview(release, candidate):
    """Rows of (package, release's version, the cut's version, note) for each package the cut changes."""
    old, new = versions(release), versions(candidate)
    rows = []
    for name in sorted(old.keys() | new.keys()):
        before, after = old.get(name), new.get(name)
        if before == after:
            continue
        if after is None:
            rows.append((name, before, "none", "removed"))
            continue
        if before is None:
            parse(name, after)
            rows.append((name, "none", after, "new"))
            continue
        b, a = parse(name, before), parse(name, after)
        if a < b:
            raise SystemExit(f"error: {name} {after} is older than the {before} release holds; "
                             f"bump it on main past {before} first")
        note = ""
        if line(a) != line(b):
            note = "breaking" if name == "kla" else "new ABI line"
        rows.append((name, before, after, note))
    return rows


def body(sha, rows):
    text = (f"Promotes main at {sha} into `release`. Land it through `release`'s merge queue, which "
            "merges it as a merge commit. See CONTRIBUTING.md's Releases.\n\n## Versions\n\n")
    if not rows:
        return text + "No package version changes.\n"
    text += "| Package | `release` | This cut | |\n| --- | --- | --- | --- |\n"
    return text + "".join(f"| {n} | {b} | {a} | {note} |\n" for n, b, a, note in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dry-run", action="store_true", help="print the PR without pushing or opening it")
    parser.add_argument("sha", nargs="?", help="the main commit to promote (default: origin/main's tip)")
    args = parser.parse_args()

    git("fetch", "--quiet", "origin",
        "+refs/heads/main:refs/remotes/origin/main", "+refs/heads/release:refs/remotes/origin/release")
    sha = git("rev-parse", "--verify", "--quiet", f"{args.sha or 'origin/main'}^{{commit}}", check=False).stdout.strip()
    if not sha:
        raise SystemExit(f"error: {args.sha} names no commit")
    if git("merge-base", "--is-ancestor", sha, "origin/main", check=False).returncode:
        raise SystemExit(f"error: {sha} is not on main; a cut promotes a main commit")
    if not git("merge-base", "--is-ancestor", sha, "origin/release", check=False).returncode:
        raise SystemExit(f"error: release already holds {sha}")

    title = f"chore(release): promote main at {sha[:12]}"
    text = body(sha, preview("origin/release", sha))
    # The preview first, so it shows even where the promotion commit below can't be made.
    print(f"{title}\n\n{text}", end="", flush=True)
    # main's tree atop release, so a backport's conflicting lines resolve toward main and the
    # queue's merge leaves release holding exactly main's tree. Dated as the main commit, so a
    # rerun after a failed `gh pr create` rebuilds the commit it pushed.
    date = git("show", "-s", "--format=%cI", sha).stdout.strip()
    os.environ.update(GIT_AUTHOR_DATE=date, GIT_COMMITTER_DATE=date)
    promotion = git("commit-tree", f"{sha}^{{tree}}", "-p", "origin/release", "-p", sha, "-m", title).stdout.strip()
    branch = f"promote/{sha}"
    if args.dry_run:
        print(f"dry run: would push {promotion} as {branch}", file=sys.stderr)
        return
    git("push", "origin", f"{promotion}:refs/heads/{branch}")
    subprocess.run(["gh", "pr", "create", "--base", "release", "--head", branch, "--title", title,
                    "--body-file", "-"], input=text, text=True, check=True)


if __name__ == "__main__":
    sys.exit(main())
