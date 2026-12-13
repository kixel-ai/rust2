"""Summarize `just ffi self-profile`'s exports: each export's wall and CPU seconds, rustc's
self-profiled time over all of its crates, and the time inside the export's own passes, which
the driver labels `rust2_ffi_*`, with the share each takes of the crate that ran it and of the
export. Needs measureme's `summarize` on PATH.

Usage: self_profile.py <dir> <export>...
"""

import json
import subprocess
import sys
from pathlib import Path

PASSES = ("rust2_ffi_collect", "rust2_ffi_leaves", "rust2_ffi_web_walk")


def seconds(d):
	return d["secs"] + d["nanos"] / 1e9


def summarize(path):
	prefix = path.with_suffix("")
	subprocess.run(["summarize", "summarize", "--json", str(prefix)], check=True, stdout=subprocess.DEVNULL)
	return json.loads(prefix.with_suffix(".json").read_text())


if len(sys.argv) < 3:
	sys.exit(__doc__)
root = Path(sys.argv[1])
print("| export | wall s | CPU s | rustc profiled s | crate | crate s | pass | calls | pass s | of crate | of export CPU |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for name in sys.argv[2:]:
	wall, cpu, _ = (float(v) for v in (root / name / "measure.tsv").read_text().split())
	crates = []
	for path in sorted((root / name / "profile").glob("*.mm_profdata")):
		data = summarize(path)
		total = seconds(data["total_time"])
		passes = {q["label"]: q for q in data["query_data"] if q["label"] in PASSES}
		crates.append((path.stem.rsplit("-", 1)[0], total, passes))
	profiled = sum(total for _, total, _ in crates)
	head = f"| {name} | {wall:.1f} | {cpu:.1f} | {profiled:.1f} |"
	for crate, total, passes in crates:
		for label in PASSES:
			q = passes.get(label)
			if q is None:
				continue
			t = seconds(q["time"])
			print(
				f"{head} {crate} | {total:.2f} | {label} | {q['invocation_count']} | {t:.3f} | {t / total:.1%} | {t / cpu:.1%} |"
			)
			head = "| | | | |"
