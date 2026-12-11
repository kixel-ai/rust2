"""Measure rust2-ffi-tests' dev opt-level: per level, the CPU an edit to ffi/tests/fixtures.rs
costs to rebuild, and the CPU each loom model and the runtime tests take to run.

Rounds alternate the levels (3, 1, 0, 3, ...), so drift in the shared host's load spreads over
all of them. Each trial sets the level in a table of nightly/Cargo.toml and builds untimed, then edits a
string in fixtures.rs to a value no earlier build had, so mbx cannot serve it, and times
`cargo test --no-run -p rust2-ffi-tests`. The loom models run straight from their binary, one
process each, with their verdict stamps removed so none replays. CPU is getrusage's user plus
system over each process tree. Prints one tab-separated row per trial and a median summary;
restores Cargo.toml and fixtures.rs on exit.

Run from the workspace root inside the dev shell: python3 bench/ffi/tests_opt_level.py [rounds]
"""

import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

LEVELS = (3, 1, 0)
MANIFEST = Path("nightly/Cargo.toml")
FIXTURES = Path("ffi/tests/fixtures.rs")
NEEDLE = '"rustc -vV names the host'
TABLE = re.compile(r"\[profile\.dev\.package\.rust2-ffi-tests\]\nopt-level = \d\n\n")
LOOM = "[profile.dev.package.loom]"
JOBS = 8


def run_tree(cmd, **kw):
	"""Wall and CPU seconds of `cmd` and every descendant it waited for."""
	start = time.monotonic()
	proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
	out = proc.stdout.read()
	_, status, usage = os.wait4(proc.pid, 0)
	proc.returncode = os.waitstatus_to_exitcode(status)
	wall = time.monotonic() - start
	if proc.returncode != 0:
		sys.exit(f"{cmd} exited {proc.returncode}:\n{out.decode()[-4000:]}")
	return wall, usage.ru_utime + usage.ru_stime, out


def set_level(text, level):
	"""Writes Cargo.toml with rust2-ffi-tests at `level`, whether or not it has a table."""
	text = TABLE.sub("", text)
	assert LOOM in text, "loom's profile table not found"
	table = f"[profile.dev.package.rust2-ffi-tests]\nopt-level = {level}\n\n"
	MANIFEST.write_text(text.replace(LOOM, table + LOOM, 1))


def build():
	wall, cpu, out = run_tree(
		["cargo", "test", "--no-run", "-p", "rust2-ffi-tests", "--message-format=json-render-diagnostics"],
		cwd=MANIFEST.parent,
	)
	exes = {}
	for line in out.splitlines():
		try:
			msg = json.loads(line)
		except ValueError:
			continue
		if msg.get("reason") == "compiler-artifact" and msg.get("executable"):
			exes[msg["target"]["name"]] = msg["executable"]
	return wall, cpu, exes


def loom(exe):
	"""CPU seconds per loom model, each in its own process."""
	# CARGO_TARGET_TMPDIR, where loom/verdict.rs keeps its stamps, is <target>/tmp.
	meta = subprocess.run(
		["cargo", "metadata", "--no-deps", "--format-version=1"], cwd=MANIFEST.parent, capture_output=True, check=True
	).stdout
	verdicts = Path(json.loads(meta)["target_directory"]) / "tmp" / "verdicts"
	shutil.rmtree(verdicts, ignore_errors=True)
	listed = subprocess.run([exe, "--list"], capture_output=True, text=True, check=True).stdout
	names = [line.split(": test")[0] for line in listed.splitlines() if line.endswith(": test")]

	def one(name):
		_, cpu, _ = run_tree([exe, "--exact", name, "--test-threads=1"], cwd="ffi/tests")
		return name, cpu

	with ThreadPoolExecutor(JOBS) as pool:
		cpu = dict(pool.map(one, names))
	# Each pass stamps there, so its absence means the models replayed from elsewhere.
	assert verdicts.is_dir(), f"no verdicts written to {verdicts}"
	return cpu


def main():
	# The merge queue's ffi recipes build on the nightly, mbx's Cargo shim ahead of it (ffi/justfile).
	nightly = os.environ.get("RUST2_TS_TOOLCHAIN")
	assert nightly, "run inside the dev shell, which exports RUST2_TS_TOOLCHAIN"
	shim = os.environ.get("RUST2_CARGO_SHIM")
	os.environ["PATH"] = os.pathsep.join([*([shim] if shim else []), f"{nightly}/bin", os.environ["PATH"]])
	rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 5
	manifest, fixtures = MANIFEST.read_text(), FIXTURES.read_text()
	assert NEEDLE in fixtures
	rows = {level: [] for level in LEVELS}
	try:
		for r in range(rounds):
			for level in LEVELS:
				set_level(manifest, level)
				FIXTURES.write_text(fixtures)
				build()
				FIXTURES.write_text(fixtures.replace(NEEDLE, f'"rustc -vV names the host {time.time_ns()}', 1))
				wall, cpu, exes = build()
				models = loom(exes["loom"])
				slow = max(models, key=models.get)
				_, runtime_cpu, _ = run_tree([exes["runtime"], "--test-threads=1"], cwd="ffi/tests")
				row = (level, r, wall, cpu, sum(models.values()), models[slow], slow, runtime_cpu)
				rows[level].append(row)
				print("\t".join(f"{v:.2f}" if isinstance(v, float) else str(v) for v in row), flush=True)
	finally:
		MANIFEST.write_text(manifest)
		FIXTURES.write_text(fixtures)
	print("level\tedit wall\tedit cpu\tloom cpu\tslowest model cpu\truntime cpu (medians)")
	for level, rs in rows.items():
		med = [statistics.median(row[i] for row in rs) for i in (2, 3, 4, 5, 7)]
		print("\t".join([str(level)] + [f"{v:.2f}" for v in med]))


if __name__ == "__main__":
	main()
