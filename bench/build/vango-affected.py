"""Reverse production hunks while keeping the pinned regression tests.

Run only from vango-affected.sh in its disposable clone. Each number selects
the new-file start of one git diff -U2 hunk at the original fix.
"""

import json
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

FIXES = {
    "6700de153e": {"ietf/error.rs": [254], "ietf/subscriber/tracks.rs": [525]},
    "a34b8c594a": {"lite/subscriber.rs": [2903, 2933, 2956]},
    "e4b1aa0eeb": {"model/group.rs": [908, 915, 1347]},
    "1ae5c5f808": {"lite/publisher.rs": [97, 265, 2090, 2134, 2150, 2161, 2178, 2358, 2660, 2672, 2731, 2745, 2751, 2841], "model/datagram.rs": [587]},
    "81ef766b10": {"model/frame.rs": [334, 345, 351, 384], "model/group.rs": [4247], "model/track.rs": [3879], "route/proof.rs": [11]},
    "6ca2ed5e35": {"model/origin.rs": [4067, 4117]},
    "e419224dca": {"model/origin.rs": [3766, 3776, 3895, 4220, 4541], "model/resume.rs": [338, 356], "model/track.rs": [5431]},
    "5c3a8c02a6": {"lite/publisher.rs": [2469, 2527]},
    "2969ee47b5": {"model/track.rs": [7463, 8194]},
    "8d3a0c54dc": {"model/track/miss.rs": [98, 130, 476]},
    "2fc1cf19c9": {"model/track.rs": [1268, 1395, 1740, 2643, 7270, 7276, 7423, 7922, 8612], "model/track/miss.rs": [658, 915, 969]},
    "35aa8663eb": {"model/resume.rs": [1239, 1258]},
    "2ebcea5749": {"model/track.rs": [2352]},
    "41118d073d": {"lite/subscriber.rs": [1215, 1319, 1342, 1354]},
    "2f84a97be1": {"lite/subscriber.rs": [1532]},
    "dffb2a43ba": {"model/track.rs": [611, 2468, 2636]},
    "d6e175f8e1": {"model/group.rs": [1866]},
    "2832aeb7b6": {"session.rs": [417]},
    "5e6c452305": {"model/resume.rs": [1182, 1202]},
    "36f82ac450": {"lite/subscribe.rs": [158]},
}


def production(rev, files):
    patch = []
    for file, starts in files.items():
        diff = subprocess.check_output(
            ["git", "diff", "--no-color", "-U2", rev + "^", rev, "--", "rs/moq-net/src/" + file],
            text=True,
        )
        header, *hunks = re.split(r"(?=^@@ -)", diff, flags=re.M)
        by_start = {int(re.search(r"\+(\d+)", h)[1]): h for h in hunks}
        patch.append(header)
        patch.extend(by_start[start] for start in starts)
    return "".join(patch)


def run(cmd, log, *args):
    report = log.with_suffix(".xml")
    with log.with_suffix(".err").open("w") as err, log.with_suffix(".out").open("w") as out:
        result = subprocess.run([*cmd, "--junit", report, *args], stdout=out, stderr=err)
    suites = {}
    for suite in ET.parse(report).iter("testsuite"):
        cases = {case.get("name"): case.find("failure") is not None for case in suite.iter("testcase")}
        if len(cases) != int(suite.get("tests")):
            raise RuntimeError(f"ambiguous cases at {log}")
        if suite.get("name") in suites or sum(cases.values()) != int(suite.get("failures")):
            raise RuntimeError(f"ambiguous suite at {log}")
        suites[suite.get("name")] = cases
    failures = {(suite, name) for suite, cases in suites.items() for name, failed in cases.items() if failed}
    if bool(failures) != bool(result.returncode) or not suites:
        raise RuntimeError(f"incomplete run at {log}")
    return suites, failures


def compare(cmd, scratch, rev, baseline):
    args, socket = cmd
    selected, found = run(args, scratch / (rev + "-selected"), "--socket", socket)
    full, failures = run(args, scratch / (rev + "-full"), "--no-cache", "--all-tests")
    if full.keys() != selected.keys() or full.keys() != baseline.keys():
        raise RuntimeError(f"target list changed at {rev}")
    log = (scratch / (rev + "-selected.err")).read_text()
    reasons = re.findall(r"^vango: affected: unfiltered:? (.+)$", log, re.M)
    targets = {}
    for suite, cases in full.items():
        if cases.keys() != baseline[suite].keys() or not selected[suite].keys() <= cases.keys():
            raise RuntimeError(f"case list changed at {rev}: {suite}")
        targets[suite] = [len(selected[suite]), len(cases)]
    filtered = {suite for suite, (n, total) in targets.items() if n < total}
    record = {
        "fix": rev,
        "selected_total": targets,
        "fallback": reasons,
        "failures": len(failures),
        "filtered_failures": sum(suite in filtered for suite, _ in failures),
        "missed": sorted(failures - found),
        "extra": sorted(found - failures),
    }
    print(json.dumps(record), flush=True)
    if failures != found:
        raise RuntimeError(f"JUnit failure mismatch at {rev}")
    return record


def goaway(cmd, scratch, baseline):
    source = Path("rs/moq-net/src/goaway.rs")
    old = subprocess.check_output(["git", "show", f"248054c847^:{source}"], text=True)
    original = source.read_text()
    before = "\t\tself.timeout = (!timeout.is_zero()).then_some(timeout);"
    if before not in old:
        raise RuntimeError("unexpected GOAWAY history")
    edit, count = re.subn(r"\t\tlet millis = timeout[^\n]*\n\t\tself.timeout = [^\n]*", before + "\n", original)
    if count != 1:
        raise RuntimeError("GOAWAY edit no longer applies")
    source.write_text(edit)
    try:
        result = compare(cmd, scratch, "248054c847", baseline)
        if not result["filtered_failures"]:
            raise RuntimeError("GOAWAY did not reproduce under selection")
        return result
    finally:
        source.write_text(original)


# Isolate executable changes from structural parts of these fixes. Keep
# helpers that the old callers no longer use and leave later spans intact.
BODIES = {
    "e4b1aa0eeb": {"model/group.rs": [908, 1347]},
    "35aa8663eb": FIXES["35aa8663eb"],
    "d6e175f8e1": FIXES["d6e175f8e1"],
    "2832aeb7b6": FIXES["2832aeb7b6"],
    "2f84a97be1": FIXES["2f84a97be1"],
    "36f82ac450": FIXES["36f82ac450"],
    "2fc1cf19c9": {"model/track.rs": [1395, 7423, 8612]},
    "6ca2ed5e35": {"model/origin.rs": [4117]},
    "dffb2a43ba": {"model/track.rs": [2468, 2636]},
    "04c1fcfd39": {"ietf/publisher.rs": [2794]},
    "73f0082bfa": {"model/group.rs": [1800, 1823]},
    "d140840f86": {"lite/subscribe.rs": [660]},
    "a1195a5800": {"model/track.rs": [7166, 7799]},
    "359dac9163": {"model/expiry.rs": [128, 147]},
    "0f4f81f9ed": {"model/origin.rs": [5228]},
    "9d5cf8d0a3": {"model/track.rs": [959]},
    "1fdd840c80": {"version.rs": [88]},
    "166f9e87bc": {"model/front.rs": [533]},
    "0513c07369": {"model/resume.rs": [1311]},
    "eb6ac57cb7": {"model/track.rs": [1632]},
    "3f3b061a99": {"model/track.rs": [1076]},
    "e33fe24cc3": {"model/track.rs": [2241]},
    "0672ad56ce": {"lite/subscriber.rs": [956]},
    "1d407691a4": {"ietf/subscriber.rs": [7928]},
    "d43ff4394b": {"ietf/subscriber.rs": [765]},
    "eb2c51738a": {"ietf/publisher.rs": [737]},
    "fb9a4fbb00": {"ietf/publisher.rs": [765]},
    "f0b8053d36": {"model/front.rs": [478]},
    "51836997ce": {"model/track.rs": [7007]},
    "e7a37f7859": {"path/mod.rs": [267]},
    "6556faf923": {"ledger.rs": [111, 255]},
    "4beebf33be": {"model/track.rs": [1095, 1150]},
    "0382d309f4": {"model/front.rs": [447]},
    "6704fa5f00": {"ietf/subscriber.rs": [5221, 5234]},
    "0a0c530c1c": {"lite/session.rs": [737]},
    "3164bce00a": {"lite/publisher.rs": [225]},
}


def body_only(rev, files):
    (file,) = files
    source = Path("rs/moq-net/src") / file
    original = source.read_text()
    edited = original
    for hunk in re.split(r"^@@ .*?@@.*?\n", production(rev, files), flags=re.M)[1:]:
        lines = hunk.splitlines(keepends=True)
        fixed = "".join(line[1:] for line in lines if line[0] != "-")
        old = "".join(line[1:] for line in lines if line[0] != "+")
        # Preserve doc changes adjacent to the executable statement.
        statement = {"36f82ac450": "\tw.varint_opt", "d140840f86": "\t\t\tfalse =>"}.get(rev)
        if statement:
            fixed, old = (next(line[1:] for line in lines if line.startswith(sign + statement)) for sign in "+-")
        if edited.count(fixed) != 1 or old.count("\n") > fixed.count("\n"):
            raise RuntimeError(f"ambiguous body at {rev}")
        edited = edited.replace(fixed, old + "\n" * (fixed.count("\n") - old.count("\n")))
    if edited == original:
        raise RuntimeError(f"empty reversion at {rev}")
    source.write_text(edited)
    return source, original


def main(exe, socket):
    scratch = Path.cwd().parent
    if Path.cwd().name != "moq" or not scratch.name.startswith("affected."):
        raise RuntimeError("run through vango-affected.sh in its temporary checkout")
    base = scratch / "pristine"
    # Only selection needs the daemon. Every independent full run disables it.
    core = [exe, "test", "--no-clippy", "--allow-warnings", "-p", "moq-net", "-v"]
    index = ["--socket", socket]
    baseline, failures = run([exe, "__vango_coverage", *core[2:]], scratch / "core-index", *index)
    if failures:
        raise RuntimeError("baseline failed")
    bodies = [goaway((core, socket), scratch, baseline)]
    cmd = [*core, "-F", "async"]
    baseline, failures = run([exe, "__vango_coverage", *cmd[2:]], scratch / "async-index", *index)
    if failures:
        raise RuntimeError("baseline failed")
    cmd = (cmd, socket)
    subprocess.run(["cp", "-a", "--reflink=auto", "target/vango", base], check=True)
    controls = []
    for label, revisions, rows in [("original", FIXES, controls), ("body", BODIES, bodies)]:
        for rev, files in revisions.items():
            if label == "body":
                source, original = body_only(rev, files)
                rev += "-body"
            else:
                patch = production(rev, files)
                subprocess.run(["git", "apply", "-R"], input=patch, text=True, check=True)
            try:
                rows.append(compare(cmd, scratch, rev, baseline))
            finally:
                if label == "body":
                    source.write_text(original)
                else:
                    subprocess.run(["git", "apply"], input=patch, text=True, check=True)
                shutil.rmtree("target/vango")
                subprocess.run(["cp", "-a", "--reflink=auto", base, "target/vango"], check=True)
        print(json.dumps({
            "campaign": label,
            "reversions": len(rows),
            "failures": sum(row["failures"] for row in rows),
            "filtered_failures": sum(row["filtered_failures"] for row in rows),
            "filtered_regressions": sum(bool(row["filtered_failures"]) for row in rows),
        }))
    if not any(row["filtered_failures"] for row in controls):
        raise RuntimeError("none of the original reversions reproduced in a filtered target")
    distinct = {row["fix"].removesuffix("-body") for row in controls + bodies if row["filtered_failures"]}
    print(json.dumps({"distinct_fixes_with_filtered_failures": len(distinct)}))
    if len(distinct) < 20:
        raise RuntimeError("fewer than 20 historical fixes exercised a regression under filtering")


if __name__ == "__main__":
    main(*sys.argv[1:])
