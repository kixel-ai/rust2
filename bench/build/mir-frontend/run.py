"""Linux-only gated experiment on trusted, pinned fixtures. See ../README.md."""
import argparse
from contextlib import ExitStack, contextmanager
import ctypes
import json
import os
from pathlib import Path
import runpy
import socket
import struct
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
bench = runpy.run_path(str(HERE.parent / "mir-vm.py"))
ROOT = bench["ROOT"]
BUILD = ROOT / ".tmp/mir-frontend"
DRIVER = BUILD / "driver/rust2-vm"
CLIENT = BUILD / "client/rust2-vm"
VANGO = BUILD / "vango"


@contextmanager
def worker(env, cpu):
    # Keep the socket path short even in deeply nested worktrees.
    with tempfile.TemporaryDirectory() as tmp, socket.socket(socket.AF_UNIX) as listener:
        path = tmp + "/worker"
        listener.bind(path)
        listener.listen()
        env.update(MIR_SOCKET=path, MIR_DRIVER=str(DRIVER))
        with subprocess.Popen(["taskset", "-c", str(cpu), DRIVER, "--serve"], stdin=listener, env=env) as child:
            # A dead worker must break the next connect instead of queueing forever.
            listener.close()
            try:
                yield child.pid
            finally:
                child.terminate()
                child.wait()


def counter(pid):
    # perf_event_open(PERF_TYPE_HARDWARE, PERF_COUNT_HW_INSTRUCTIONS).
    # Inherit into compiler threads, exclude kernel and hypervisor like instructions:u.
    syscall = {"aarch64": 241, "x86_64": 298}[os.uname().machine]
    attr = struct.pack("IIQQQQQ16x", 0, 64, 1, 0, 0, 0, (1 << 1) | (1 << 5) | (1 << 6))
    fd = ctypes.CDLL(None, use_errno=True).syscall(syscall, attr, pid, -1, -1, 0)
    if fd < 0:
        raise OSError(ctypes.get_errno(), "perf_event_open")
    return os.fdopen(fd, "rb", buffering=0)


def snapshot(pid, event):
    # Linux MAKE_PROCESS_CPUCLOCK(pid, CPUCLOCK_SCHED), user + system across all threads.
    return time.clock_gettime_ns((~pid << 3) | 2), struct.unpack("Q", event.read(8))[0]


def timed(cmd, cwd, env, cpu, pid=None):
    perf = cwd / "perf.csv"
    phases = Path(env["MIR_PHASES"])
    phases.write_text("")
    # Restore PATH after perf prepends its helpers, or scripts see an environment edit.
    args = ["taskset", "-c", str(cpu), "perf", "stat", "-x,", "--no-scale", "-e", "instructions:u",
            "-o", perf, "--", "env", "PATH=" + env["PATH"], *cmd]
    with ExitStack() as stack:
        output = stack.enter_context(tempfile.TemporaryFile())
        if pid:
            # A thread left alive by a previous session would evade inheritance.
            if len(list(Path(f"/proc/{pid}/task").iterdir())) != 1:
                raise RuntimeError("worker has surviving compiler threads")
            event = stack.enter_context(counter(pid))
            before, start = snapshot(pid, event)
        with subprocess.Popen(args, cwd=cwd, env=env, stdout=output) as p:
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
        if pid:
            after, end = snapshot(pid, event)
        elapsed = usage.ru_utime + usage.ru_stime
        instructions = bench["instruction_count"](perf.read_text())
        output.seek(0)
        text = output.read().decode()
        if p.returncode:
            raise RuntimeError((p.returncode, text, perf.read_text()))
        row = dict(peak_kib=usage.ru_maxrss)
        if pid:
            if after <= before or end <= start:
                raise RuntimeError("worker did no work")
            row.update(worker_cpu=(after - before) / 1e9, worker_instructions=end - start,
                       rss_kib=int(Path(f"/proc/{pid}/status").read_text().split("VmRSS:")[1].split()[0]))
            elapsed += row["worker_cpu"]
            instructions += row["worker_instructions"]
    row.update(cpu=elapsed, instructions=instructions)
    if cmd[0] == VANGO:
        times = {k: float(v) for k, v in map(str.split, phases.read_text().splitlines())}
        trace = Path(env["CARGO_TARGET_DIR"]) / "vango/.explain"
        actions = json.loads((trace / ((trace / "last").read_text() + ".json")).read_text())["actions"]
        driver, = [a["cpu_ns"] / 1e9 for a in actions if "--test" in a["invocation"]["args"]
                   and a["invocation"]["program"].endswith("/rust2-vm")]
        row.update(workspace=elapsed - driver - row.get("worker_cpu", 0),
                   hashing=times["hashed"] - times["hash"], execute=times["executed"] - times["execute"])
        if "rustc" in times:
            row.update(analysis=times["lower"] - times["rustc"], lower=times["lowered"] - times["lower"])
    return text, row


def compare(case, cwd, opts):
    _, selection, count = bench["CASES"][case]
    variants = ["incremental", "checked", "resident"]
    source = cwd / "src/lib.rs"
    edit = [HERE.parent / "edit.sh", source]
    subprocess.run(edit, check=True)
    commands = {}
    base = [VANGO, "test", "--no-cache", "--mir", "--json", "--"]
    with ExitStack() as stack:
        for variant in variants:
            env = dict(os.environ, CARGO_TARGET_DIR=str(cwd / "target" / variant), MIR_PHASES=str(cwd / "phases"))
            if variant == "incremental":
                # taskset must not shrink mbx's shared scheduler to one core.
                env.setdefault("MBX_SCHEDULER_CPUS", subprocess.check_output(["nproc"], text=True).strip())
                env.update(MBX_LEARNED_INCREMENTAL="false", MBX_INCREMENTAL="true", CARGO_INCREMENTAL="1")
                cmd = ["cargo", "test", "--locked", "--lib"]
                subprocess.run([*cmd, "--no-run"], cwd=cwd, env=env, check=True)
                commands[variant] = ([*cmd, "--", "--test-threads=1", *selection], env, None)
            else:
                binary = CLIENT if variant == "resident" else DRIVER
                env["PATH"] = str(binary.parent) + os.pathsep + env["PATH"]
                pid = stack.enter_context(worker(env, opts.cpu)) if variant == "resident" else None
                subprocess.run([*base, "no_such_test"], cwd=cwd, env=env, check=True, stdout=subprocess.DEVNULL)
                commands[variant] = ([*base, *selection], env, pid)
                if case == "kla-serial":
                    bench["check_threaded"](cwd, base, env)
        expected = None
        for i in range(opts.runs):
            subprocess.run(edit, check=True)
            edited = source.read_bytes()
            for variant in variants[i % len(variants):] + variants[:i % len(variants)]:
                source.write_bytes(edited)
                cmd, env, pid = commands[variant]
                text, row = timed(cmd, cwd, env, opts.cpu, pid)
                tests = bench["passing"](text, variant != "incremental")
                if variant != "incremental" and "analysis" not in row:
                    raise RuntimeError(("edit did not reach rustc", row))
                if len(tests) != count or expected is not None and tests != expected:
                    raise RuntimeError((case, variant, tests, expected))
                expected = tests
                print(json.dumps(dict(case=case, trial=i, variant=variant, tests=count, **row)), flush=True)
                if variant == "checked" and i == 0:
                    replay, row = timed(cmd, cwd, env, opts.cpu)
                    if replay != text or "analysis" in row:
                        raise RuntimeError(("expected a replay", replay, row))
                    print(json.dumps(dict(case=case, trial=i, variant="replay", **row)), flush=True)
        # A different selection also updates incremental state. Run it after all paired edits.
        subprocess.run(edit, check=True)
        _, env, _ = commands["checked"]
        text, row = timed([*base, "no_such_test"], cwd, env, opts.cpu)
        if bench["passing"](text, True) or "analysis" not in row:
            raise RuntimeError(("expected checked empty selection", text, row))
        print(json.dumps(dict(case=case, variant="empty", **row)), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", choices=bench["CASES"], action="append")
    parser.add_argument("--moq", type=Path, default=Path.home() / "work/moq")
    parser.add_argument("--cpu", type=int, default=2)
    parser.add_argument("--runs", type=int, default=5)
    opts = parser.parse_args()
    if opts.runs < 1:
        parser.error("--runs must be positive")
    with tempfile.TemporaryDirectory(dir=ROOT / ".tmp") as tmp:
        paths = {}
        for case in opts.case or bench["CASES"]:
            name = bench["CASES"][case][0]
            if name not in paths:
                paths[name] = bench["prepare_lib"](name, Path(tmp), opts.moq)
            compare(case, paths[name], opts)


if __name__ == "__main__":
    main()
