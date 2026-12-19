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
VARIANTS = ["incremental", "non-incremental", "miri", "vango", "mir-vm-checked"]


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


def prepare_lib(name, work, repo):
    cwd = prepare(name, work, repo)
    # Match cargo test --lib even on vango's native lane.
    manifest = cwd / "Cargo.toml"
    text = manifest.read_text().replace("[package]", "[package]\nautotests = false")
    if "[lib]" not in text:
        text += "\n[lib]\n"
    manifest.write_text(text.replace("[lib]", "[lib]\ndoctest = false"))
    return cwd


def check_threaded(cwd, cmd, env):
    threaded = re.findall(r"fn ((?:canonical_)?threads_\w+)\(\)", (cwd / "src/lib.rs").read_text())
    if len(threaded) != 5:
        raise SystemExit(f"unexpected threaded tests: {threaded}")
    for test in threaded:
        refusal = subprocess.run([*cmd, "tests::" + test], cwd=cwd, env=env, text=True, capture_output=True)
        report = json.loads(refusal.stdout)
        if (refusal.returncode != 1 or report["tests"] or report["error"]["kind"] != "Refusal"
                or not report["error"]["span"].startswith("src/")):
            raise SystemExit(refusal.stdout + refusal.stderr)


def passing(output, mir):
    if not mir:
        return sorted(re.findall(r"^test (\S+) (?:- should panic )?\.\.\. ok$", output, re.M))
    result = json.loads(output)
    tests = sorted(t["name"] for t in result["outcomes"] if t["result"] == "pass")
    if (result["tier"] != "mir" or result["result"] != "pass" or result["error"] is not None
            or len(tests) != result["tests"] or len(tests) != len(result["outcomes"])):
        raise SystemExit(output)
    return tests


def cpu():
    child = resource.getrusage(resource.RUSAGE_CHILDREN)
    return child.ru_utime + child.ru_stime


def instruction_count(log):
    # Hybrid PMUs report one row per core type, even on a pinned run.
    total = 0
    for line in log.splitlines():
        fields = line.split(",")
        if len(fields) < 4 or "instructions" not in fields[2]:
            continue
        count, _, _, runtime = fields[:4]
        if count == "<not counted>" and runtime == "0":
            continue
        total += int(count)
    if not total:
        raise ValueError(log)
    return total


def run(command, cwd, env, perf):
    start = cpu()
    result = subprocess.run(command, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE)
    elapsed = cpu() - start
    if result.returncode:
        raise SystemExit(result.stdout or f"{command} failed ({result.returncode})")
    return result.stdout, elapsed, instruction_count(perf.read_text()) if perf is not None else ""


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
        if variant == "mir-vm-checked":
            cmd = [VANGO, "test", "--no-cache", "--mir", "--json", "--", *selection]
            subprocess.run([VANGO, "test", "--no-cache", "--mir", "no_such_test"], cwd=cwd, check=True,
                           stdout=subprocess.DEVNULL)
            if case == "kla-serial":
                check_threaded(cwd, cmd[:-2], env)
        elif variant == "vango":
            cmd = [VANGO, "test", "--no-clippy", "--allow-warnings", "--no-cache", "--host"]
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
            output, seconds, instructions = run(timed, cwd, env, perf)
            tests = passing(output, variant == "mir-vm-checked")
            if len(tests) != count or expected is not None and tests != expected:
                raise SystemExit(f"wrong tests: {case} {variant} {tests} vs {expected}\n{output}")
            expected = tests
            print(f"{case},{i},{variant},{seconds:.6f},{instructions}", flush=True)
            if opts.diagnostics and variant == "mir-vm-checked":
                replay, seconds, instructions = run(timed, cwd, env, perf)
                if replay != output:
                    raise SystemExit("bytecode replay diverged")
                print(f"{case},{i},replay-mir,{seconds:.6f},{instructions}", flush=True)
                # The empty selection also saves rustc incremental state. Give it
                # its own edit so it cannot prewarm the timed selection.
                subprocess.run(edit, check=True)
                floor = [*timed[:-len(cmd)], *cmd[:4], "no_such_test"]
                out, seconds, instructions = run(floor, cwd, env, perf)
                if "tier=mir pass tests=0" not in out:
                    raise SystemExit(out)
                print(f"{case},{i},empty-mir,{seconds:.6f},{instructions}", flush=True)
    source.write_text(original)


def varints(opts, work):
    # Pair the loop with an empty selection to factor out dependency checks,
    # process startup and workspace discovery.
    cwd = prepare("codec", work, opts.moq)
    perf = cwd / "perf.csv"
    for i in range(opts.runs + 1):
        for count, selection in enumerate(["no_such_test", "test::varints"]):
            cmd = ["taskset", "-c", str(opts.cpu), "perf", "stat", "-x,", "--no-scale",
                   "-e", opts.event, "-o", perf, "--", "env", "PATH=" + os.environ["PATH"], VANGO, "test", "--no-cache", "--mir", selection]
            out, seconds, instructions = run(cmd, cwd, os.environ, perf)
            if f"tier=mir pass tests={count}" not in out:
                raise SystemExit(out)
            if i:
                print(f"varints-{count},{i},replay,{seconds:.6f},{instructions}", flush=True)


def buffers(opts, work):
    # Replay directly, sharing the guest dependency and excluding Cargo from each sample.
    (work / "src").mkdir()
    (work / "src/lib.rs").write_bytes((HERE / "buffers.rs").read_bytes())
    (work / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="buffers"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nbytes="=1.12.1"\n')
    native = passing(subprocess.check_output(["cargo", "test", "--lib"], cwd=work, text=True), False)
    head = ROOT / "nightly/target/release/rust2-vm"
    drivers = [opts.buffers.resolve(), head]
    _, sysroot = json.loads(subprocess.check_output([head, "--print-mir-toolchain"]))
    flags = f"--sysroot={sysroot}\x1f-Zalways-encode-mir\x1f-Zmir-opt-level=0"
    messages = subprocess.check_output(["cargo", "check", "--tests", "--message-format=json"],
                                       cwd=work, text=True, env=dict(os.environ, CARGO_ENCODED_RUSTFLAGS=flags))
    lib, = [f for m in map(json.loads, messages.splitlines()) if m.get("target", {}).get("name") == "bytes"
            for f in m["filenames"] if f.endswith(".rmeta")]
    args = ["--test", "--edition=2024", "src/lib.rs", "--extern", f"bytes={lib}", "--out-dir", work, "-Zmir-opt-level=0"]
    if not native:
        raise SystemExit("no native buffer tests")
    for case in native:
        commands = [[vm, "test", "--json", case, "--", *args, "--sysroot", sysroot] for vm in drivers]
        for i in range(opts.runs + 1):
            for index in [i % 2, 1 - i % 2]:
                command = commands[index]
                variant = ("base", "head")[index]
                output, seconds, _ = run(command, work, os.environ, None)
                if passing(output, True) != [case]:
                    raise SystemExit(output)
                if i:
                    print(f"{case},{i},{variant},{seconds:.6f},", flush=True)
                elif opts.diagnostics:
                    # Count only guest execution. Keep simulated instructions
                    # separate from CPU measurements on the uninstrumented VM.
                    profile = work / f"callgrind.{case}.{variant}"
                    sim = ["valgrind", "--tool=callgrind", "--toggle-collect=*Program*execute",
                           f"--callgrind-out-file={profile}", *command]
                    if subprocess.check_output(sim, cwd=work, text=True) != output:
                        raise SystemExit("simulated buffer replay diverged")
                    count = int(re.search(r"^summary: (\d+)", profile.read_text(), re.M)[1])
                    if not count:
                        raise SystemExit("no guest instructions counted")
                    print(f"{case},0,sim-{variant},,{count}", flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--moq", type=Path, default=Path.home() / "work/moq")
    p.add_argument("--case", choices=CASES, action="append")
    p.add_argument("--variant", choices=VARIANTS, action="append")
    p.add_argument("--runs", type=int, default=3)
    p.add_argument("--buffers", type=Path, metavar="BASE_VM")
    p.add_argument("--varints", action="store_true")
    p.add_argument("--diagnostics", action="store_true")
    p.add_argument("--cpu", type=int, default=0)
    p.add_argument("--event", default="instructions:u")
    opts = p.parse_args()
    os.environ["PATH"] = str(ROOT / "nightly/target/release") + os.pathsep + os.environ["PATH"]
    print("case,round,variant,cpu_seconds,instructions", flush=True)
    (ROOT / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / ".tmp") as tmp:
        if opts.buffers:
            return buffers(opts, Path(tmp))
        if opts.varints:
            return varints(opts, Path(tmp))
        paths = {}
        for case in opts.case or CASES:
            name = CASES[case][0]
            if name not in paths:
                paths[name] = prepare_lib(name, Path(tmp), opts.moq)
            compare(case, paths[name], opts)


if __name__ == "__main__":
    main()
