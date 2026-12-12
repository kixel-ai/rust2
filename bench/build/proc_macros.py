"""Reports moq-relay's proc-macro subtree from perf-rustc.sh's per-compile records, and the share of it
each moq Cargo.lock change since a date invalidates.

The subtree is every proc-macro compile and every library compile reachable from one through `--extern`,
plus the build-script compile of a package whose every library compile is in it: the work that eliding
proc-macro builds would skip. Build-script runs are not rustc and are left out.

Usage: python3 -I proc_macros.py UNITS-DIR MOQ-CHECKOUT SINCE
"""

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path


def unit_id(path: str) -> str:
    """`.../libsyn-abc.rlib` or `.../libserde_derive-abc.so` -> `syn-abc`."""
    name = Path(path).name.removeprefix("lib")
    return re.sub(r"\.(rlib|rmeta|so|dylib|dll)$", "", name)


def subtree(units: dict[str, dict]) -> set[str]:
    todo = [key for key, unit in units.items() if "proc-macro" in unit["types"]]
    seen = set(todo)
    while todo:
        for dep in units[todo.pop()]["deps"]:
            if dep not in seen:
                seen.add(dep)
                todo.append(dep)
    libs: dict[tuple[str, str], list[str]] = {}
    for key, unit in units.items():
        if unit["crate"] != "build_script_build":
            libs.setdefault((unit["package"], unit["version"]), []).append(key)
    for key, unit in units.items():
        own = libs.get((unit["package"], unit["version"]), [])
        if unit["crate"] == "build_script_build" and own and all(lib in seen for lib in own):
            seen.add(key)
    return seen


def lock(rev: str, src: Path) -> set[tuple[str, str]]:
    text = subprocess.run(["git", "-C", src, "show", f"{rev}:Cargo.lock"], capture_output=True, text=True)
    if text.returncode != 0:
        return set()
    return {(p["name"], p["version"]) for p in tomllib.loads(text.stdout).get("package", [])}


def main() -> None:
    units_dir, src, since = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
    units: dict[str, dict] = {}
    for path in units_dir.glob("*.json"):
        unit = json.loads(path.read_text())
        units[unit["crate"] + unit["extra"]] = unit
    for unit in units.values():
        unit["deps"] = [d for d in map(unit_id, unit["externs"]) if d in units]
    tree = subtree(units)
    total = sum(u["instructions"] for u in units.values())
    tree_total = sum(units[k]["instructions"] for k in tree)
    g = 1e9
    print(f"Every compile of a clean `cargo build -p moq-relay`: {len(units)} compiles, {total / g:.0f}G instructions.")
    print(
        f"The proc-macro subtree: {len(tree)} compiles, {tree_total / g:.1f}G instructions, "
        f"{100 * tree_total / total:.1f}% of the build.\n"
    )
    print("| compile | kind | instructions (G) |\n| --- | --- | ---: |")
    for key in sorted(tree, key=lambda k: -units[k]["instructions"]):
        unit = units[key]
        kind = "build script" if unit["crate"] == "build_script_build" else ",".join(unit["types"])
        print(f"| {unit['package']} {unit['version']} | {kind} | {unit['instructions'] / g:.2f} |")

    # Which subtree compiles each package's change reruns: its own, and every compile above it.
    packages = {units[k]["package"] for k in tree}
    above: dict[str, set[str]] = {}
    for key in tree:
        stack, reach = [key], set()
        while stack:
            for dep in units[stack.pop()]["deps"]:
                if dep not in reach:
                    reach.add(dep)
                    stack.append(dep)
        for dep in reach | {key}:
            above.setdefault(units[dep]["package"], set()).add(key)
    log = subprocess.run(
        ["git", "-C", src, "log", "--first-parent", "--format=%H %cs", f"--since={since}", "origin/main", "--", "Cargo.lock"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.split("\n")
    rows, changes, invalidating, spent = [], 0, 0, 0
    for line in filter(None, log):
        rev, date = line.split()
        before, after = lock(f"{rev}^", src), lock(rev, src)
        changed = {name for name, _ in before ^ after} & packages
        changes += 1
        if not changed:
            continue
        invalidating += 1
        rerun = set().union(*(above.get(name, set()) for name in changed))
        cost = sum(units[k]["instructions"] for k in rerun)
        spent += cost
        rows.append(f"| {date} | {rev[:9]} | {', '.join(sorted(changed))} | {cost / g:.1f} |")
    print(
        f"\nSince {since}, {changes} commits on moq's main changed Cargo.lock; {invalidating} changed a package in the "
        f"subtree, rerunning {spent / g:.0f}G instructions of it in all (on the pinned graph).\n"
    )
    print("| date | commit | subtree packages changed | rerun (G) |\n| --- | --- | --- | ---: |")
    print("\n".join(rows))


main()
