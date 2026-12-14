#!/usr/bin/env python3
"""Refuse a release promotion whose merge tree differs from the promoted main commit's.

usage: python3 -I - < sh/promotion.py, or sh/promotion.py, in the merge group's checkout

queue-build.yml pipes main's copy into this on `release`'s groups, since a cut of an older main
commit carries none. `release`'s queue builds one entry per group (`max_entries_to_build` 1), so
HEAD's second parent is always the PR being promoted.

When HEAD is a merge whose second parent, the PR head, is a promotion commit built by `just cut`
(two parents, the second a commit on origin/main, subject `chore(release): promote main at
<prefix of that commit>`), HEAD's tree must equal that commit's tree: a promotion lands only as
the tree cut from main. A backport that reached `release` after the cut and edited a file the cut
left unchanged survives the merge, so the group would publish a tree that is not main's. Any
other HEAD passes.
"""

import re
import subprocess
import sys

SUBJECT = re.compile(r"chore\(release\): promote main at ([0-9a-f]{12})")


def git(*args, check=True):
    result = subprocess.run(["git", *args], capture_output=True, text=True)
    if check and result.returncode:
        raise SystemExit(f"error: git {' '.join(args)}: {result.stderr.strip()}")
    return result


def parents(commit):
    """A commit's parents, in order."""
    return git("rev-list", "--parents", "-n1", commit).stdout.split()[1:]


def promoted_commit(head):
    """The main commit HEAD's second parent promotes, or None if that is no promotion."""
    merged = parents(head)
    if len(merged) != 2:
        return None
    promotion = merged[1]
    cut = parents(promotion)
    match = SUBJECT.fullmatch(git("show", "-s", "--format=%s", promotion).stdout.strip())
    if len(cut) != 2 or match is None or not cut[1].startswith(match.group(1)):
        return None
    if git("rev-parse", "--verify", "--quiet", "origin/main^{commit}", check=False).returncode:
        raise SystemExit("error: origin/main is missing, so a promotion's second parent can't be checked against it")
    if git("merge-base", "--is-ancestor", cut[1], "origin/main", check=False).returncode:
        return None
    return cut[1]


def main():
    if len(sys.argv) > 1:
        raise SystemExit(__doc__.splitlines()[2])
    sha = promoted_commit("HEAD")
    if sha is None:
        return
    differing = git("diff-tree", "-r", "--no-renames", "--name-only", sha, "HEAD").stdout.split("\n")[:-1]
    if not differing:
        return
    listed = "".join(f"\n  {path}" for path in differing)
    raise SystemExit(
        f"error: this group's tree is not main at {sha}'s: a change reached `release` after the cut "
        f"and survived the merge in{listed}\n"
        f"Close the promotion PR, delete `promote/{sha}` on origin (`git push origin --delete promote/{sha}`, "
        f"since `just cut` pushes without force), then run `just cut {sha}` again to cut over the new `release`."
    )


if __name__ == "__main__":
    main()
