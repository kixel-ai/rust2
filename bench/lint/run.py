"""Shadow parity and cost of `vango lint` against cargo-shear and cargo-sort.

Usage: python3 -I bench/lint/run.py VANGO CARGO_SHEAR CARGO_SORT RUST2_COPY MOQ_COPY

Each case of cases.json names a checkout, `rust2` or `moq`, the manifest and source edits to make in
it, and the workspace directories to lint, run in a scratch copy of each that the caller supplies. For each, the script runs all three tools on the edited copy, restores
it, and compares verdicts: cargo-shear fails exactly when `vango lint` reports an unused or misplaced
dependency, with the same dependency names, and `cargo sort --check` fails exactly when it reports an
unsorted manifest. It prints one line per case and exits 1 on any mismatch the case does not expect.

Then it times each side over every rust2 workspace and over moq, as their lints run them: the
median wall and CPU seconds (user and system, of the tools and their children) of five runs each.
"""

import json
import os
import re
import statistics
import subprocess
import time
import sys
from pathlib import Path

SHEAR_ERROR = re.compile(r"× (?:unused|misplaced) (?:workspace )?dependency `([^`]+)`")
VANGO_SHEAR = re.compile(r": (?:no target uses dependency|only tests, benches, and examples use|no member inherits `\[workspace\.dependencies\]`) `([^`]+)`")


def run(args, cwd):
    return subprocess.run(args, cwd=cwd, capture_output=True, text=True)


def verdicts(vango, shear, sort, root, dirs, sort_skip):
    ours = run([vango, "lint", *dirs], root)
    # A finding exits 1, as an error does, but only an error prints `error:`.
    if ours.returncode not in (0, 1) or "error:" in ours.stderr:
        raise SystemExit(f"vango lint failed in {root}:\n{ours.stderr}")
    our_shear = sorted(set(VANGO_SHEAR.findall(ours.stdout)))
    our_sort = "is not sorted" in ours.stdout
    their_shear, their_sort = set(), False
    for d in dirs:
        result = run([shear, "shear", d], root)
        their_shear.update(SHEAR_ERROR.findall(result.stdout + result.stderr))
        if result.returncode not in (0, 1):
            raise SystemExit(f"cargo-shear failed in {root}/{d}:\n{result.stdout}{result.stderr}")
        if sort_skip:
            # As the checkout's own lint runs it: every member but the ones `cargo hakari` orders.
            metadata = json.loads(run(["cargo", "metadata", "--no-deps", "--format-version", "1"], Path(root) / d).stdout)
            paths = [str(Path(p["manifest_path"]).parent) for p in metadata["packages"] if p["name"] not in sort_skip]
            result = run([sort, "sort", "--check", "--no-format", d, *paths], root)
        else:
            manifest = (Path(root) / d / "Cargo.toml").read_text()
            flags = ["--workspace"] if "[workspace]" in manifest and "members" in manifest else []
            result = run([sort, "sort", *flags, "--check", "--no-format", d], root)
        their_sort |= result.returncode != 0
    return (our_shear, our_sort), (sorted(their_shear), their_sort)


def main():
    vango, shear, sort, rust2, moq = sys.argv[1:]
    roots = {"rust2": rust2, "moq": moq}
    cases = json.loads((Path(__file__).parent / "cases.json").read_text())
    failed = False
    for case in cases:
        root = Path(roots[case["root"]])
        saved = {}
        for path, edit in case.get("edits", {}).items():
            file = root / path
            saved[file] = file.read_text() if file.exists() else None
            text = saved[file] or ""
            if "replace" in edit:
                old, new = edit["replace"]
                if old not in text:
                    raise SystemExit(f"{case['name']}: {path} lacks {old!r}")
                text = text.replace(old, new, 1)
            else:
                text = edit["write"]
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(text)
        locks = {root / d / "Cargo.lock": (root / d / "Cargo.lock").read_text() for d in case["dirs"]}
        try:
            # Lock what the edits added, as a developer's next cargo command would: vango lint
            # reads an added dependency's library name from its locked, unpacked package.
            for d in case["dirs"]:
                fetched = run(["cargo", "fetch", "--quiet"], root / d)
                if fetched.returncode != 0:
                    raise SystemExit(f"{case['name']}: cargo fetch failed in {d}:\n{fetched.stderr}")
            ours, theirs = verdicts(vango, shear, sort, root, case["dirs"], case.get("sort_skip", []))
        finally:
            for file, text in saved.items():
                if text is None:
                    file.unlink()
                else:
                    file.write_text(text)
            for file, text in locks.items():
                file.write_text(text)
        expected = case.get("differs")
        same = ours == theirs
        status = "same" if same else ("differs as expected" if expected else "MISMATCH")
        failed |= not same and not expected
        print(f"{case['name']}: {status}: vango {ours}, cargo-shear/sort {theirs}" + (f" ({expected})" if expected else ""))
    rust2_dirs = [".", "nightly", "ffi/fixtures", "nightly/ts/fixtures", "nightly/ts/fixtures/model",
                  "nightly/ts/fixtures/bindgen", "nightly/ts/fixtures/encoder", "nightly/ts/flate"]
    for name, root, dirs, skip in [("rust2", rust2, rust2_dirs, []), ("moq", moq, ["."], ["workspace-hack"])]:
        ours = measure(lambda: run([vango, "lint", *dirs], root))
        theirs = measure(lambda: verdicts_of_theirs(shear, sort, root, dirs, skip))
        print(f"{name}: vango lint {ours[0]:.2f} s wall, {ours[1]:.2f} CPU s; cargo-shear and cargo-sort {theirs[0]:.2f} s wall, {theirs[1]:.2f} CPU s")
    sys.exit(1 if failed else 0)


def verdicts_of_theirs(shear, sort, root, dirs, skip):
    for d in dirs:
        run([shear, "shear", d], root)
        if skip:
            metadata = json.loads(run(["cargo", "metadata", "--no-deps", "--format-version", "1"], Path(root) / d).stdout)
            paths = [str(Path(p["manifest_path"]).parent) for p in metadata["packages"] if p["name"] not in skip]
            run([sort, "sort", "--check", "--no-format", d, *paths], root)
        else:
            manifest = (Path(root) / d / "Cargo.toml").read_text()
            flags = ["--workspace"] if "[workspace]" in manifest and "members" in manifest else []
            run([sort, "sort", *flags, "--check", "--no-format", d], root)


def measure(action, runs=5):
    """The median wall and CPU seconds of `action`, after one warm-up run."""
    action()
    walls, cpus = [], []
    for _ in range(runs):
        before, start = os.times(), time.perf_counter()
        action()
        after = os.times()
        walls.append(time.perf_counter() - start)
        cpus.append(after.children_user - before.children_user + after.children_system - before.children_system)
    return statistics.median(walls), statistics.median(cpus)


if __name__ == "__main__":
    main()
