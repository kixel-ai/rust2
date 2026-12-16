"""Interleave same-edit, same-verdict runs on the build benchmark corpus."""

import argparse
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import tarfile
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MOQ = next(c for c in tomllib.loads((HERE / "corpus.toml").read_text())["corpus"] if c["name"] == "moq")
KLA_REV = "652fdf13c563e8192013ae74f99a9f864c224595"
VANGO = ROOT / "target/release/vango"
CASES = {
    "codec-one": ("codec", ["test::zigzag"], 1),
    "codec-all": ("codec", [], 8),
    "kla-one": ("kla", ["visits_each_state_once"], 1),
    "kla-serial": ("kla", ["--skip", "threads_"], 27),
    "moq-hub": ("moq", ["coding::", "route::view::"], 25),
}
VARIANTS = ["incremental", "non-incremental", "miri", "vango", "mir-vm-yolo", "mir-vm-prove", "mir-vm-checked"]


def archive(repo, revision, dest):
    with tempfile.TemporaryFile() as stream:
        subprocess.run(["git", "-C", repo, "archive", revision], stdout=stream, check=True)
        stream.seek(0)
        with tarfile.open(fileobj=stream) as files:
            files.extractall(dest, filter="data")


def prepare(name, work, repo):
    dest = work / name
    if name == "moq":
        archive(repo, tomllib.loads((ROOT / "moq.toml").read_text())["build_rev"], dest)
        return (dest / MOQ["hub"]).parents[1]
    if name == "kla":
        archive(ROOT, KLA_REV + ":kla", dest)
        return dest
    archive(ROOT, "HEAD:nightly/ts/fixtures", dest)
    return dest / "codec"


def cpu():
    child = resource.getrusage(resource.RUSAGE_CHILDREN)
    return child.ru_utime + child.ru_stime


def run(command, cwd, env, perf):
    start = cpu()
    result = subprocess.run(command, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE)
    elapsed = cpu() - start
    if result.returncode:
        raise SystemExit(result.stdout or f"{command} failed ({result.returncode})")
    counters = [s.split(",") for s in perf.read_text().splitlines() if "instructions" in s]
    instructions = sum(int(row[0]) for row in counters if row[0].isdigit())
    if not instructions:
        raise SystemExit(perf.read_text())
    return result.stdout, elapsed, instructions


def compare(case, cwd, opts):
    name, selection, count = CASES[case]
    variants = opts.variant or VARIANTS
    native = ["--locked", "--lib"]
    perf = cwd / "perf.csv"
    source = cwd / "src/lib.rs"
    original = source.read_text()
    edit = [HERE / "edit.sh", source]
    subprocess.run(edit, check=True)
    commands = {}
    for variant in variants:
        env = os.environ.copy()
        if variant.startswith("mir-vm"):
            flags = {"mir-vm-yolo": ["--yolo"], "mir-vm-prove": ["--yolo", "--prove"],
                     "mir-vm-checked": ["--mir"]}[variant]
            cmd = [VANGO, "test", "--no-cache", *flags, "--json", "--", *selection]
            subprocess.run([VANGO, "test", "--no-cache", *flags, "no_such_test"], cwd=cwd, check=True,
                           stdout=subprocess.DEVNULL)
            if case == "kla-serial":
                threaded = re.findall(r"fn ((?:canonical_)?threads_\w+)\(\)", original)
                if len(threaded) != 5:
                    raise SystemExit(f"unexpected threaded tests: {threaded}")
                for test in threaded:
                    refusal = subprocess.run([*cmd[:-2], "tests::" + test], cwd=cwd,
                                             text=True, capture_output=True)
                    report = json.loads(refusal.stdout)
                    if (refusal.returncode != 1 or report["tests"] or report["error"]["kind"] != "Refusal"
                            or not report["error"]["span"].startswith("src/")):
                        raise SystemExit(refusal.stdout + refusal.stderr)
        elif variant == "vango":
            cmd = [VANGO, "test", "--no-cache", "--host"]
            subprocess.run([*cmd, "--no-run"], cwd=cwd, env=env, check=True)
            cmd.extend(["--", *selection])
        else:
            cargo = ["cargo"]
            if variant == "miri":
                cargo.append("miri")
            else:
                # Keep the host cache for dependencies, but do not let learned
                # incremental override the two experiments based on run order.
                inc = variant == "incremental"
                env["MBX_LEARNED_INCREMENTAL"] = "false"
                env["MBX_INCREMENTAL"] = str(inc).lower()
                env["CARGO_INCREMENTAL"] = str(int(inc))
                env["CARGO_TARGET_DIR"] = str(cwd / "target" / variant)
            cmd = [*cargo, "test", *native]
            subprocess.run([*cmd, "--no-run"], stdout=subprocess.DEVNULL, env=env, cwd=cwd, check=True)
            cmd.extend(["--", "--test-threads=1", *selection])
        commands[variant] = (cmd, env)
    expected = None
    for i in range(opts.runs):
        # One benchmark edit per round, identical bytes for all variants.
        subprocess.run(edit, check=True)
        edited = source.read_bytes()
        order = variants[i % len(variants):] + variants[:i % len(variants)]
        for variant in order:
            cmd, env = commands[variant]
            source.write_bytes(edited)
            # perf prepends its helpers to PATH, which would invalidate every build script.
            timed = ["taskset", "-c", str(opts.cpu), "perf", "stat", "-x,", "--no-scale",
                     "-e", opts.event, "-o", perf, "--", "env", "PATH=" + env["PATH"], *cmd]
            if opts.diagnostics and variant == "mir-vm-yolo":
                floor = [*timed[:-len(cmd)], *cmd[:4], "no_such_test"]
                out, seconds, instructions = run(floor, cwd, env, perf)
                if "tier=yolo pass tests=0" not in out:
                    raise SystemExit(out)
                print(f"{case},{i},empty-yolo,{seconds:.6f},{instructions}", flush=True)
            output, seconds, instructions = run(timed, cwd, env, perf)
            if variant.startswith("mir-vm"):
                result = json.loads(output)
                tests = sorted(t["name"] for t in result["outcomes"] if t["result"] == "pass")
                if result["tier"] != ("yolo" if variant == "mir-vm-yolo" else "mir"):
                    raise SystemExit(output)
            else:
                tests = sorted(re.findall(r"^test (\S+) (?:- should panic )?\.\.\. ok$", output, re.M))
            if len(tests) != count or expected is not None and tests != expected:
                raise SystemExit(f"wrong tests: {case} {variant} {tests} vs {expected}\n{output}")
            expected = tests
            print(f"{case},{i},{variant},{seconds:.6f},{instructions}", flush=True)
            if opts.diagnostics and variant == "mir-vm-yolo":
                replay, seconds, instructions = run(timed, cwd, env, perf)
                if replay != output:
                    raise SystemExit("bytecode replay diverged")
                print(f"{case},{i},replay-yolo,{seconds:.6f},{instructions}", flush=True)
    source.write_text(original)


def varints(opts, work):
    # Pair the loop with an empty selection to factor out dependency checks,
    # process startup and workspace discovery.
    cwd = prepare("codec", work, opts.moq)
    perf = cwd / "perf.csv"
    for i in range(opts.runs + 1):
        for count, selection in enumerate(["no_such_test", "test::varints"]):
            cmd = ["taskset", "-c", str(opts.cpu), "perf", "stat", "-x,", "--no-scale",
                   "-e", opts.event, "-o", perf, "--", "env", "PATH=" + os.environ["PATH"], VANGO, "test", "--no-cache", "--yolo", selection]
            out, seconds, instructions = run(cmd, cwd, os.environ, perf)
            if f"tier=yolo pass tests={count}" not in out:
                raise SystemExit(out)
            if i:
                print(f"varints-{count},{i},replay,{seconds:.6f},{instructions}", flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--moq", type=Path, default=Path.home() / "work/moq")
    p.add_argument("--case", choices=CASES, action="append")
    p.add_argument("--variant", choices=VARIANTS, action="append")
    p.add_argument("--runs", type=int, default=3)
    p.add_argument("--varints", action="store_true")
    p.add_argument("--diagnostics", action="store_true")
    p.add_argument("--cpu", type=int, default=0)
    p.add_argument("--event", default="instructions:u")
    opts = p.parse_args()
    os.environ["PATH"] = str(ROOT / "nightly/target/release") + os.pathsep + os.environ["PATH"]
    print("case,round,variant,cpu_seconds,instructions", flush=True)
    (ROOT / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / ".tmp") as tmp:
        if opts.varints:
            return varints(opts, Path(tmp))
        paths = {}
        for case in opts.case or CASES:
            name = CASES[case][0]
            if name not in paths:
                paths[name] = prepare(name, Path(tmp), opts.moq)
                # Match cargo test --lib even on vango's native lane.
                manifest = paths[name] / "Cargo.toml"
                text = manifest.read_text().replace("[package]", "[package]\nautotests = false")
                if "[lib]" not in text:
                    text += "\n[lib]\n"
                manifest.write_text(text.replace("[lib]", "[lib]\ndoctest = false"))
            compare(case, paths[name], opts)


if __name__ == "__main__":
    main()
