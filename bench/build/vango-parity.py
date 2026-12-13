#!/usr/bin/env python3
"""Compare `cargo test` and `vango test` logs for bench/build/vango.sh, failing on any difference.

Usage: vango-parity.py --src DIR --diff FILE CARGO_LOG CARGO_STATUS VANGO_LOG VANGO_STATUS

Each test is keyed by its target, its name, and its outcome. A target is the `Running` or `Doc-tests` header
above the test, with cargo's `unittests ` prefix dropped and vango's absolute source path reduced to the
path relative to its package, which is how cargo prints it, plus how many earlier targets (in another
package) printed the same header. Both tools run packages in the same order, which keeps `src/lib.rs` of
one package apart from another's. Exits 1, printing why, when:
- either tool crashed: cargo exits 0 or 101 and vango 0 or 1 unless a test run went wrong, and a target
  with no `test result:` line died before finishing;
- one tool failed tests and the other did not;
- either logged no tests;
- the keyed outcomes differ, which `--diff` receives in full.
"""

import argparse
import difflib
import re
import sys
from pathlib import Path

HEADER = re.compile(r"^\s+Running (?:unittests )?(?P<path>.+?) \(.*\)$|^\s+Doc-tests (?P<doc>\S+)$")
# A test that spawns cargo shares its stderr, so the child's output can land between libtest's `... ` and the
# outcome, or inside it; the second alternative takes the first outcome word of such a line.
TEST = re.compile(
    r"^test (?P<name>.*?) \.\.\. (?:(?P<outcome>ok|FAILED|ignored)(?:, .*)?|.*?(?P<late>ok|FAILED|ignored).*)$"
)
RESULT = re.compile(r"^test result: ")
# Cargo's exit code for failing tests and vango's, which exits 1 for anything its harness failed.
PASS_OR_FAIL = {"cargo": (0, 101), "vango": (0, 1)}


class Parsed:
    def __init__(self, tool, log, src):
        self.tool = tool
        self.outcomes = []
        self.problems = []
        target = None
        finished = True
        seen = {}
        for line in log.splitlines():
            header = HEADER.match(line)
            if header:
                if not finished:
                    self.problems.append(f"{tool}: {target} never printed `test result:`")
                target = header["doc"] and f"doc-tests {header['doc']}" or self.relative(header["path"], src)
                seen[target] = seen.get(target, 0) + 1
                target = f"{target} #{seen[target]}"
                finished = False
            elif TEST.match(line):
                found = TEST.match(line)
                if target is None:
                    self.problems.append(f"{tool}: test {found['name']} ran outside any target")
                    target = "?"
                self.outcomes.append(f"{target}\t{found['name']}\t{found['outcome'] or found['late']}")
            elif RESULT.match(line):
                finished = True
        if not finished:
            self.problems.append(f"{tool}: {target} never printed `test result:`")
        self.outcomes.sort()

    @staticmethod
    def relative(path, src):
        """Cargo's path as printed, or vango's absolute one relative to the package holding it."""
        path = Path(path)
        if not path.is_absolute():
            return path.as_posix()
        for parent in path.parents:
            if (parent / "Cargo.toml").is_file():
                return path.relative_to(parent).as_posix()
            if parent == src:
                break
        return path.as_posix()

    @property
    def failed(self):
        return sum(line.endswith("\tFAILED") for line in self.outcomes)


def compare(src, cargo_log, cargo_status, vango_log, vango_status, diff_path):
    """Return the report lines and whether the tools agree."""
    cargo = Parsed("cargo", cargo_log, src)
    vango = Parsed("vango", vango_log, src)
    report = [
        f"Tests under cargo: {len(cargo.outcomes)} ({cargo.failed} failed), exit {cargo_status}.",
        f"Tests under vango: {len(vango.outcomes)} ({vango.failed} failed), exit {vango_status}.",
    ]
    problems = cargo.problems + vango.problems
    for tool, status in (("cargo", cargo_status), ("vango", vango_status)):
        if status not in PASS_OR_FAIL[tool]:
            problems.append(f"{tool} exited {status}, which is a crash, not a pass or failing tests")
    if (cargo_status == 0) != (vango_status == 0):
        problems.append(f"exit statuses differ: cargo {cargo_status}, vango {vango_status}")
    for parsed in (cargo, vango):
        if not parsed.outcomes:
            problems.append(f"{parsed.tool} ran no tests")
    diff = list(difflib.unified_diff(cargo.outcomes, vango.outcomes, "cargo", "vango", lineterm=""))
    Path(diff_path).write_text("\n".join(diff) + "\n" if diff else "")
    if diff:
        problems.append(f"outcomes differ; see {diff_path}:")
        problems.extend(diff[:40])
        if len(diff) > 40:
            problems.append(f"... {len(diff) - 40} more lines")
    if problems:
        return report + problems, False
    return report + ["Every test has the same outcome."], True


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--src", required=True, type=Path)
    parser.add_argument("--diff", required=True)
    parser.add_argument("cargo_log", type=Path)
    parser.add_argument("cargo_status", type=int)
    parser.add_argument("vango_log", type=Path)
    parser.add_argument("vango_status", type=int)
    args = parser.parse_args()
    lines, same = compare(
        args.src,
        args.cargo_log.read_text(errors="replace"), args.cargo_status,
        args.vango_log.read_text(errors="replace"), args.vango_status,
        args.diff,
    )
    print("\n".join(lines))
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
