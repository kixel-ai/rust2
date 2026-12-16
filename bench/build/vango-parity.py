#!/usr/bin/env python3
"""Compare `cargo test` and `vango test` logs for bench/build/vango.sh, failing on any difference.

Usage: vango-parity.py [--labels LEFT RIGHT] --diff FILE LEFT_LOG LEFT_STATUS RIGHT_LOG RIGHT_STATUS

The runs are `cargo test` and `vango test` unless `--labels` names another pairing, such as Cargo with
its shim or vango with unified and per-target links.

Each test is keyed by its target, its name, and its outcome. A target is the `Running` or `Doc-tests` header
above the test, which `vango test` prints as cargo does (`unittests src/lib.rs`, `tests/x.rs`), plus how many
earlier targets (in another package) printed the same header. Both tools run packages in the same order,
which keeps `src/lib.rs` of one package apart from another's. Exits 1, printing why, when:
- either tool crashed: cargo exits 0 or 101 and vango 0 or 1 unless a test run went wrong, and a target
  with a `running N tests` line or test outcome after its last `test result:` line died before finishing;
- one tool failed tests and the other did not;
- either logged no tests;
- a target's `test result:` counts differ from the test lines parsed, as when a child process's output
  garbled one;
- the keyed outcomes differ, which `--diff` receives in full.
"""

import argparse
import difflib
import re
import sys
from collections import Counter
from pathlib import Path

HEADER = re.compile(r"^\s+Running (?P<path>.+?) \(.*\)$|^\s+Doc-tests (?P<doc>\S+)$")
TEST = re.compile(r"^test (?P<name>.*) \.\.\. (?P<outcome>ok|FAILED|ignored)(?:, .*)?$")
# libtest's start of a run; doctests print one per run, so a target may hold several.
RUNNING = re.compile(r"^running \d+ tests?$")
RESULT = re.compile(r"^test result: \w+\. (?P<passed>\d+) passed; (?P<failed>\d+) failed; (?P<ignored>\d+) ignored;")
# The exits for passing or failing tests: cargo's 101, and vango's 1 for anything its harness failed.
PASS_OR_FAIL = {"cargo": (0, 101), "shim": (0, 101), "vango": (0, 1)}


class Parsed:
    def __init__(self, tool, log):
        self.tool = tool
        self.outcomes = []
        self.problems = []
        target = None
        # Tests parsed since the last summary; a target may print several, as doctests do for compile-fail ones.
        counts = Counter()
        awaiting = False
        seen = Counter()
        for line in log.splitlines():
            header = HEADER.match(line)
            found = TEST.match(line)
            result = RESULT.match(line)
            if header:
                if awaiting:
                    self.problems.append(f"{tool}: {target} never printed `test result:`")
                name = f"doc-tests {header['doc']}" if header["doc"] else header["path"]
                seen[name] += 1
                target, counts, awaiting = f"{name} #{seen[name]}", Counter(), True
            elif RUNNING.match(line) and target is not None:
                awaiting = True
            elif found:
                if target is None:
                    self.problems.append(f"{tool}: test {found['name']} ran outside any target")
                    target = "?"
                counts[found["outcome"]] += 1
                awaiting = True
                self.outcomes.append(f"{target}\t{found['name']}\t{found['outcome']}")
            elif result and target is not None:
                reported = (int(result["passed"]), int(result["failed"]), int(result["ignored"]))
                parsed = (counts["ok"], counts["FAILED"], counts["ignored"])
                if reported != parsed:
                    self.problems.append(
                        f"{tool}: {target} reported {reported} passed/failed/ignored "
                        f"but its lines parse to {parsed}"
                    )
                counts, awaiting = Counter(), False
        if awaiting:
            self.problems.append(f"{tool}: {target} never printed `test result:`")
        self.outcomes.sort()

    @property
    def failed(self):
        return sum(line.endswith("\tFAILED") for line in self.outcomes)


def compare(left_log, left_status, right_log, right_status, diff_path, labels=("cargo", "vango")):
    """Return the report lines and whether the two runs agree."""
    (left_name, right_name), statuses = labels, (left_status, right_status)
    left, right = Parsed(left_name, left_log), Parsed(right_name, right_log)
    report = [
        f"Tests under {parsed.tool}: {len(parsed.outcomes)} ({parsed.failed} failed), exit {status}."
        for parsed, status in zip((left, right), statuses)
    ]
    problems = left.problems + right.problems
    for parsed, status in zip((left, right), statuses):
        if status not in PASS_OR_FAIL.get(parsed.tool, (0, 1)):
            problems.append(f"{parsed.tool} exited {status}, which is a crash, not a pass or failing tests")
        if not parsed.outcomes:
            problems.append(f"{parsed.tool} ran no tests")
    if (left_status == 0) != (right_status == 0):
        problems.append(f"exit statuses differ: {left_name} {left_status}, {right_name} {right_status}")
    diff = list(difflib.unified_diff(left.outcomes, right.outcomes, left_name, right_name, lineterm=""))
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
    parser.add_argument("--diff", required=True)
    parser.add_argument("--labels", nargs=2, default=("cargo", "vango"), metavar="NAME")
    parser.add_argument("left_log", type=Path)
    parser.add_argument("left_status", type=int)
    parser.add_argument("right_log", type=Path)
    parser.add_argument("right_status", type=int)
    args = parser.parse_args()
    lines, same = compare(
        args.left_log.read_text(errors="replace"), args.left_status,
        args.right_log.read_text(errors="replace"), args.right_status,
        args.diff, args.labels,
    )
    print("\n".join(lines))
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
