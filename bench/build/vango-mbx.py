#!/usr/bin/env python3
"""Compare stock Cargo, Cargo through mbx, and Cargo through vango-shim on one workload.

Each cache starts empty with a private store. `cold` fills it from one worktree, `restored` builds a
second worktree, and `edit-1` and `edit-2` rewrite a marker in the second worktree's hub crate. Stock
Cargo has nothing to restore, so its edits follow its cold build.

CPU counts every process a leg starts, the shim's detached uploads and the daemon included: through a
cgroup on Linux, a job object on Windows, and on macOS a preloaded library that keeps the shim's
launcher until its worker exits (which holds Cargo too, so wall time there is an upper bound).
Instructions are Linux's alone. Run from the dev shell; see README.md, "vango-shim against mbx".
"""

import argparse, contextlib, json, os, pathlib, platform, re, secrets, shutil, signal, subprocess, sys, tempfile, threading, time, tomllib

LINUX, MAC, WINDOWS = (sys.platform.startswith(p) for p in ("linux", "darwin", "win"))
EXE = ".exe" if WINDOWS else ""
BENCH = pathlib.Path(__file__).resolve().parent
ROOT = BENCH.parent.parent
EVENTS = "instructions,instructions:u"
# The fleet's settings that change what mbx stores or compiles. Its scheduler and collector serve a
# shared host, so a private store runs without them.
MBX = """incremental = false
learned_incremental = true
shared_incremental = false
share_workspace_root = true
[scheduler]
enabled = false
[gc]
auto = false
"""
HOLD = r"""
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
static void hold(int code) {
    if (!strcmp(getprogname(), "vango-shim") || !strcmp(getprogname(), "cargo"))
        while (wait(0) > 0) {}
    exit(code);
}
__attribute__((used, section("__DATA,__interpose"))) static struct { void *to, *from; } pair = {hold, exit};
"""


def workloads():
    """name: (tree, directory, command, file each edit rewrites)."""
    test = moq()["test"]
    vango = [f"-p{n}" for n in ("vango", "vango-cache", "vango-exec", "vango-shim", "vangod")]
    drivers = [f"-prust2-{n}" for n in ("extract", "lite", "pure", "ts", "vm")]
    fused = ["--config", "build.rustc-workspace-wrapper='clippy-driver'"]
    host = "x86_64-unknown-linux-gnu" if platform.machine() == "x86_64" else "aarch64-unknown-linux-gnu"
    return {
        "moq-check": ("moq", ".", ["cargo", "check", "-p", "moq-relay"], None),
        "moq-build": ("moq", ".", ["cargo", "build", "-p", "moq-relay"], None),
        "moq-test": ("moq", ".", ["cargo", "nextest", "run", "--no-run", *test], "rs/moq-net/src/lib.rs"),
        "moq-fuzz": ("moq", ".", ["cargo", "build", "--target", host, "-p", "moq-net", "--lib"], None),
        "vango": ("rust2", ".", ["cargo", "build", "--all-targets", *vango], "vango/crates/vango-cache/src/lib.rs"),
        "vango-clippy": ("rust2", ".", ["cargo", "test", "--no-run", *fused, *vango], None),
        "std-wasm": ("rust2", ".", ["cargo", "test", "--no-run", "--target", "wasm32-wasip1", "-p", "rust2-std"], None),
        "std-native": ("rust2", ".", ["cargo", "test", "--no-run", "-p", "rust2-std"], None),
        "trybuild": ("trybuild", ".", ["cargo", "test"], None),
        "drivers": ("rust2", "nightly", ["cargo", "build", *drivers], "nightly/driver/src/lib.rs"),
        "ts-moq": ("rust2", ".", ["just", "ts", "moq"], None),
        "ffi-api": ("rust2", ".", ["just", "ffi", "test", "-E", "test(/^api_/)"], None),
    }


# What cargo-fuzz passes on a stable host without its sanitizer runtime, which a library does not link.
FUZZ = "--cfg fuzzing -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table"


def moq():
    corpus = tomllib.loads((BENCH / "corpus.toml").read_text())["corpus"]
    return next(c for c in corpus if c["name"] == "moq")


def run(*args, **kwargs):
    return subprocess.run([str(a) for a in args], check=True, text=True, stdout=subprocess.PIPE, **kwargs).stdout


def checkout(tree, dest):
    if tree == "rust2":
        for name in run("git", "-C", ROOT, "ls-files", "-z").split("\0")[:-1]:
            source, target = ROOT / name, dest / name
            target.parent.mkdir(parents=True, exist_ok=True)
            if source.is_symlink() or source.is_file():
                shutil.copy2(source, target, follow_symlinks=False)
        # Cargo's vcs probes stop here rather than at whatever holds the scratch directory.
        git = ["git", "-C", dest, "-c", "user.name=bench", "-c", "user.email=bench@localhost", "-c", "core.hooksPath="]
        run("git", "init", "-q", dest)
        run(*git, "add", "-A")
        run(*git, "commit", "-q", "--no-gpg-sign", "-m", "tree")
        return
    if tree == "trybuild":
        # One compile-fail case, whose expected diagnostics stock Cargo writes in main().
        files = {
            "Cargo.toml": '[package]\nname = "ui"\nversion = "0.0.0"\nedition = "2024"\n[dev-dependencies]\ntrybuild = "=1.0.111"\n[workspace]\n',
            "src/lib.rs": "pub fn takes(_: u32) {}\n",
            "tests/ui.rs": '#[test]\nfn ui() {\n\ttrybuild::TestCases::new().compile_fail("tests/ui/*.rs");\n}\n',
            "tests/ui/mismatch.rs": 'fn main() {\n\tui::takes("text");\n}\n',
        }
        for name, text in files.items():
            (dest / name).parent.mkdir(parents=True, exist_ok=True)
            (dest / name).write_text(text)
        return
    rev = tomllib.loads((ROOT / "moq.toml").read_text())["build_rev"]
    run("git", "init", "-q", dest)
    run("git", "-C", dest, "fetch", "-q", "--no-tags", "--depth=1", moq()["git"], rev)
    run("git", "-C", dest, "-c", "core.autocrlf=false", "checkout", "-q", "--detach", "FETCH_HEAD")


def remove(tree):
    """Delete a scratch tree, including the read-only outputs mbx stores."""

    def force(call, path, _):
        for target in (os.path.dirname(path), path):
            os.chmod(target, 0o700)
        call(path)

    shutil.rmtree(tree, onerror=force)


def edit(path):
    lines = [l for l in path.read_text(encoding="utf-8").splitlines(True) if "__rust2_bench_edit" not in l]
    lines.append(f'#[doc = "rust2 bench edit"] pub fn __rust2_bench_edit() -> u64 {{ {time.time_ns()} }}\n')
    path.write_text("".join(lines), encoding="utf-8", newline="")


def perf(path):
    """Kernel and user instructions, then user alone, unscaled and summed over core types."""
    total = [0, 0]
    for line in path.read_text().splitlines():
        fields = line.split(",")
        if len(fields) > 2 and "instructions" in fields[2] and fields[0].isdigit():
            total[fields[2].endswith("u")] += int(fields[0])
    return total


class Cgroup:
    """A child of this script's delegated systemd scope, or nothing elsewhere."""

    def __init__(self, name):
        own = pathlib.Path("/proc/self/cgroup").read_text().split(":", 2)[2].strip()
        self.dir = pathlib.Path("/sys/fs/cgroup" + own) / name
        self.dir.mkdir()

    def join(self):
        (self.dir / "cgroup.procs").write_text(str(os.getpid()))

    def procs(self):
        return (self.dir / "cgroup.procs").read_text().split()

    def cpu(self):
        return int(re.search(r"usage_usec (\d+)", (self.dir / "cpu.stat").read_text())[1]) / 1e6


if WINDOWS:
    import ctypes
    from ctypes import wintypes

    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateJobObjectW.restype = wintypes.HANDLE
    k32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    k32.QueryInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p]
    k32.GetProcessTimes.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(ctypes.c_uint64)] * 4
    k32.OpenProcess.restype = wintypes.HANDLE
    k32.CloseHandle.argtypes = [wintypes.HANDLE]
    k32.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    k32.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.c_void_p]
    k32.K32GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]

    class Accounting(ctypes.Structure):
        _fields_ = [("user", ctypes.c_int64), ("kernel", ctypes.c_int64), ("period", ctypes.c_int64 * 2),
                    ("faults", wintypes.DWORD), ("total", wintypes.DWORD), ("active", wintypes.DWORD),
                    ("terminated", wintypes.DWORD)]

    class Job:
        def __init__(self):
            self.handle = k32.CreateJobObjectW(None, None)

        def add(self, process):
            if not k32.AssignProcessToJobObject(self.handle, int(process._handle)):
                raise ctypes.WinError(ctypes.get_last_error())

        def busy(self):
            """Whether anything but MSVC's lingering helpers still runs in the job."""
            pids = (ctypes.c_size_t * 4097)()
            k32.QueryInformationJobObject(self.handle, 3, pids, ctypes.sizeof(pids), None)
            for pid in pids[1 : 1 + (pids[0] >> 32)]:
                process = k32.OpenProcess(0x1000, False, pid)
                if process:
                    name, size = ctypes.create_unicode_buffer(1024), wintypes.DWORD(1024)
                    k32.QueryFullProcessImageNameW(process, 0, name, ctypes.byref(size))
                    k32.CloseHandle(process)
                    if pathlib.PureWindowsPath(name.value).name.lower() not in ("", "mspdbsrv.exe", "vctip.exe"):
                        return True
            return False

        def read(self):
            info = Accounting()
            if not k32.QueryInformationJobObject(self.handle, 1, ctypes.byref(info), ctypes.sizeof(info), None):
                raise ctypes.WinError(ctypes.get_last_error())
            return (info.user + info.kernel) / 1e7

    def process_cpu(process):
        t = [ctypes.c_uint64() for _ in range(4)]
        k32.GetProcessTimes(int(process._handle), *t)
        return (t[2].value + t[3].value) / 1e7

    def process_peak(process):
        info = (ctypes.c_size_t * 10)()  # cb and PageFaultCount share the first word.
        k32.K32GetProcessMemoryInfo(int(process._handle), info, 72)
        return info[1]


class Daemon:
    """A private vangod, counted apart from the builds it serves."""

    def __init__(self, bench, name, *flags):
        self.vangod = bench.release / f"vangod{EXE}"
        self.runtime = bench.sockets / name
        self.runtime.mkdir(mode=0o700)
        self.socket = f"vango-mbx-{os.getpid()}-{name}" if WINDOWS else str(self.runtime / "vango.sock")
        if WINDOWS:
            self.socket = "\\\\.\\pipe\\" + self.socket
        self.cgroup = Cgroup(f"daemon-{name}") if LINUX else None
        self.process = subprocess.Popen(
            [self.vangod, "--socket", self.socket, "serve", "--directory", bench.scratch / f"store-{name}", *flags],
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            preexec_fn=self.cgroup.join if LINUX else None,
        )
        self.lines, self.log = [], bench.out / f"vangod-{name}.log"
        for line in self.process.stdout:
            self.lines.append(line.strip())
            if self.lines[-1] == "ready":
                break
        else:
            raise SystemExit("vangod did not start: " + "\n".join(self.lines))
        threading.Thread(target=self.drain, daemon=True).start()

    def drain(self):
        with open(self.log, "w") as log:
            shutil.copyfileobj(self.process.stdout, log)

    def cpu(self):
        if LINUX:
            return self.cgroup.cpu()
        if WINDOWS:
            return process_cpu(self.process)
        parts = re.split("[:-]", run("ps", "-o", "time=", "-p", self.process.pid).strip())
        return sum(float(p) * 60**i for i, p in enumerate(reversed(parts)))

    @contextlib.contextmanager
    def counted(self, path):
        if not LINUX:
            yield
            return
        counter = subprocess.Popen(["perf", "stat", "--no-scale", "-x,", "-e", EVENTS, "-o", path, "-p", str(self.process.pid)])
        time.sleep(0.3)  # Let it attach; the daemon idles until the leg starts.
        try:
            yield
        finally:
            counter.send_signal(signal.SIGINT)
            counter.wait()

    def ask(self, *args):
        return run(self.vangod, "--socket", self.socket, *args)

    def stop(self):
        """End the daemon, returning its peak resident memory in MiB."""
        if WINDOWS:
            peak = process_peak(self.process)
            self.process.kill()
            self.process.wait()
        else:
            self.process.terminate()
            peak = os.wait4(self.process.pid, 0)[2].ru_maxrss * (1024 if LINUX else 1)
            self.process.returncode = 0
        return peak / 2**20


class Bench:
    def __init__(self, args):
        self.args, self.release = args, args.release.resolve()
        cache = pathlib.Path(os.environ.get("XDG_CACHE_HOME", pathlib.Path.home() / ".cache"))
        cache.mkdir(exist_ok=True)
        # The stores share a filesystem with the worktrees, so every cache can clone files.
        self.scratch = pathlib.Path(tempfile.mkdtemp(prefix="vmb-", dir=cache)).resolve()
        self.sockets = self.scratch if WINDOWS else pathlib.Path(tempfile.mkdtemp(prefix="vmb-", dir="/tmp"))
        self.out = args.out.resolve()
        self.out.mkdir(parents=True, exist_ok=True)
        self.legs = 0
        dirs = [d for d in os.environ["PATH"].split(os.pathsep) if d]
        if args.toolchain:
            dirs.insert(0, str(args.toolchain))
        # Any cache's Cargo on PATH would wrap every arm.
        self.path = [d for d in dirs if "mbx" not in pathlib.Path(d).parts and not (pathlib.Path(d) / "mbx-target").exists()]
        self.hold = None
        if MAC:
            source, self.hold = self.scratch / "hold.c", self.scratch / "hold.dylib"
            source.write_text(HOLD)
            run("cc", "-dynamiclib", "-o", self.hold, source)

    def env(self, arm, home):
        env = {k: v for k, v in os.environ.items() if not re.match("CARGO|RUST(C|DOC|FLAGS|UP_TOOLCHAIN)|MBX|VANGO|CI$|TF_BUILD$", k)}
        env["CARGO_HOME"] = str(self.home)
        if arm != "mbx":
            # Cargo's default, which a config file above the scratch directory may turn off. mbx keeps its own state.
            env["CARGO_INCREMENTAL"] = "1"
        path = list(self.path)
        if arm == "mbx":
            (home / "config/mbx").mkdir(parents=True, exist_ok=True)
            (home / "config/mbx/config.toml").write_text(MBX)
            env |= {"XDG_CONFIG_HOME": str(home / "config"), "MBX_CONFIG_DIR": str(home / "config/mbx"), "MBX_CACHE_DIR": str(home / "store")}
            path.insert(0, str(self.args.mbx))
        elif arm == "shim":
            shims = home / "bin"
            shims.mkdir(parents=True, exist_ok=True)
            shutil.copy2(self.release / f"vango-shim{EXE}", shims / f"cargo{EXE}")
            env["XDG_CACHE_HOME"] = str(home / "xdg")
            env |= {"VANGO_PIPE": self.daemon.socket, "LOCALAPPDATA": str(home / "xdg")} if WINDOWS else {"XDG_RUNTIME_DIR": str(self.daemon.runtime)}
            path.insert(0, str(shims))
        # rust2's recipes put this directory ahead of the toolchain they pick.
        env.pop("RUST2_CARGO_SHIM", None)
        if arm != "cargo":
            env["RUST2_CARGO_SHIM"] = path[0]
        if self.args.workload == "moq-fuzz":
            env["RUSTFLAGS"] = FUZZ
        if self.args.rustflags:
            env["RUSTFLAGS"] = self.args.rustflags
        env["PATH"] = os.pathsep.join(path)
        return env

    def leg(self, arm, step, env, cwd, command):
        """Run one build to the end of everything it started and return its costs."""
        self.legs += 1
        tag = f"{self.args.workload}-{arm}-{step}"
        summaries = self.scratch / f"summaries-{self.legs}"
        summaries.mkdir()
        report = self.out / f"{tag}.mbx.json"
        env = env | {"VANGO_SUMMARY_DIR": str(summaries), "MBX_STATS_REPORT": str(report)}
        daemon = self.daemon if arm == "shim" else None
        row = {"workload": self.args.workload, "arm": arm, "step": step, "load": os.getloadavg()[0] if not WINDOWS else None}
        before = daemon.cpu() if daemon else 0
        counts, dcounts = self.scratch / f"{tag}.perf", self.scratch / f"{tag}.daemon.perf"
        with open(self.out / f"{tag}.log", "w") as log, daemon.counted(dcounts) if daemon else contextlib.nullcontext():
            options = {"cwd": cwd, "env": env, "stdout": log, "stderr": subprocess.STDOUT, "stdin": subprocess.DEVNULL}
            if LINUX:
                group, wall = Cgroup(f"leg-{self.legs}"), self.scratch / "wall"
                # The inner shell keeps perf counting until the leg's detached processes exit.
                script = ('start=$EPOCHREALTIME; code=0; "${@:3}" || code=$?; echo "$start $EPOCHREALTIME" >"$1"; '
                          'while mapfile -t p <"$2/cgroup.procs" && ((${#p[@]} > 1)); do sleep 0.02; done; exit $code')
                inner = ["bash", "-c", script, "leg", wall, group.dir, *command]
                # Only the shell joins the group, so its last process is itself.
                joined = ["bash", "-c", 'echo $BASHPID >"$1/cgroup.procs"; exec "${@:2}"', "join", group.dir, *inner]
                code = subprocess.run(["perf", "stat", "--no-scale", "-x,", "-e", EVENTS, "-o", counts, "--", *joined], **options).returncode
                begin, end = map(float, wall.read_text().split())
                row |= {"wall": end - begin, "cpu": group.cpu()}
            elif WINDOWS:
                # A PDB server of its own, which would otherwise be another build's to share and to end.
                env["_MSPDBSRV_ENDPOINT_"] = f"vmb-{os.getpid()}-{self.legs}"
                job, start = Job(), time.monotonic()
                command = [shutil.which(command[0], path=env["PATH"]), *command[1:]]
                process = subprocess.Popen(command, **options)
                job.add(process)
                code = process.wait()
                row["wall"] = time.monotonic() - start
                while job.busy():
                    time.sleep(0.02)
                row["cpu"] = job.read()
                k32.TerminateJobObject(job.handle, 0)
            else:
                start, used = time.monotonic(), os.times()
                env["DYLD_INSERT_LIBRARIES"] = str(self.hold)
                code = subprocess.run(command, **options).returncode
                now = os.times()
                row["wall"] = time.monotonic() - start
                row["cpu"] = now.children_user + now.children_system - used.children_user - used.children_system
            if daemon:
                daemon.ask("flush")
        if code:
            raise SystemExit(f"{tag} failed: " + (self.out / f"{tag}.log").read_text()[-3000:])
        if LINUX:
            row["instructions"], row["user_instructions"] = perf(counts)
        if daemon:
            row["daemon_cpu"] = daemon.cpu() - before
            row["cpu"] += row["daemon_cpu"]
            if LINUX:
                extra = perf(dcounts)
                row["daemon_instructions"] = extra[0]
                row["instructions"] += extra[0]
                row["user_instructions"] += extra[1]
            total = {}
            for file in summaries.glob("vango-*.json"):
                for key, value in json.loads(file.read_text()).items():
                    if key == "misses":
                        for reason, n in value.items():
                            total.setdefault("misses", {}).setdefault(reason, 0)
                            total["misses"][reason] += n
                    else:
                        total[key] = total.get(key, 0) + value
            row["actions"] = total
        elif arm == "mbx":
            stats = json.loads(report.read_text())
            keep = ("hits", "misses", "unconsulted", "incremental_compilations", "bypasses", "remote_absent_blobs")
            row["actions"] = {k: stats.get(k) for k in keep}
        with open(self.out / "results.jsonl", "a") as results:
            results.write(json.dumps(row) + "\n")
        print(json.dumps(row), flush=True)
        return row

    def main(self):
        tree, cwd, command, hub = workloads()[self.args.workload]
        self.home = self.scratch / "cargo-home"
        self.home.mkdir()
        user = pathlib.Path(os.environ.get("CARGO_HOME", pathlib.Path.home() / ".cargo"))
        for name in ("registry", "git"):
            (user / name).mkdir(parents=True, exist_ok=True)
            if WINDOWS:
                run("cmd", "/c", "mklink", "/J", self.home / name, user / name)
            else:
                (self.home / name).symlink_to(user / name)
        base = self.scratch / "base"
        base.mkdir()
        checkout(tree, base)
        real = shutil.which("cargo", path=os.pathsep.join(self.path))
        env = self.env("cargo", None)
        if tree == "trybuild":
            subprocess.run([real, "test", "-q"], cwd=base, check=True, env=env | {"TRYBUILD": "overwrite"})
            shutil.rmtree(base / "target")
        subprocess.run([real, "fetch", "--locked", "-q"], cwd=base / cwd, check=True, env=env)
        full = command
        if command[0] == "cargo":
            full = [*command, "--locked", "--build-jobs" if "nextest" in command else "--jobs", str(self.args.jobs)]
        for arm in self.args.arms.split(","):
            home = self.scratch / arm
            home.mkdir()
            trees = {}
            for name in "ab":
                trees[name] = home / name
                shutil.copytree(base, trees[name], symlinks=True)
            if arm == "shim":
                self.daemon = Daemon(self, "main", *(self.hub() if self.args.hub else ()))
            env = self.env(arm, home)
            last = "a" if arm == "cargo" else "b"
            self.leg(arm, "cold", env, trees["a"] / cwd, full)
            if arm != "cargo":
                self.leg(arm, "restored", env, trees["b"] / cwd, full)
            for n in (1, 2) if hub else ():
                edit(trees[last] / hub)
                self.leg(arm, f"edit-{n}", env, trees[last] / cwd, full)
            if arm == "shim" and self.args.hub:
                # A second, empty daemon restores a third worktree through the first over loopback.
                main = self.daemon
                url = next(line.removeprefix("hub ") for line in main.lines if line.startswith("hub "))
                shutil.copytree(base, home / "c", symlinks=True)
                self.daemon = Daemon(self, "peer", "--remote", f"http://{url}", "--remote-token", self.scratch / "token")
                self.leg(arm, "remote", self.env(arm, home), home / "c" / cwd, full)
                print("peer", self.daemon.ask("status", "--json").strip(), self.daemon.ask("stats", "--json").strip())
                self.daemon.stop()
                self.daemon = main
            if arm == "shim":
                stats = json.loads(self.daemon.ask("stats", "--json"))
                peak = self.daemon.stop()
                with open(self.out / "daemon.jsonl", "a") as log:
                    log.write(json.dumps({"workload": self.args.workload, "peak_rss_mib": peak, "stats": stats}) + "\n")
                print(f"vangod peak RSS {peak:.1f} MiB, damaged blobs {stats['damaged_blobs']}")

    def hub(self):
        token = secrets.token_hex(32)
        digest = run("b3sum", "--no-names", input=token).strip()
        grants = {digest: {"read": ["local"], "write": ["local"]}}
        (self.scratch / "token").write_text(token)
        (self.scratch / "tokens.json").write_text(json.dumps(grants))
        return "--hub", "127.0.0.1:0", "--hub-tokens", self.scratch / "tokens.json"

    def close(self):
        if getattr(self, "daemon", None) and self.daemon.process.returncode is None:
            self.daemon.process.kill()
        if not self.args.keep:
            remove(self.scratch)
            if self.sockets != self.scratch:
                remove(self.sockets)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("workload", choices=workloads())
    parser.add_argument("--release", type=pathlib.Path, required=True, help="directory holding vangod and vango-shim")
    parser.add_argument("--mbx", type=pathlib.Path, required=True, help="directory of the Cargo shim `mbx setup` installs")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="directory for results.jsonl, daemon.jsonl and build logs")
    parser.add_argument("--toolchain", type=pathlib.Path, help="toolchain bin directory put first on PATH")
    parser.add_argument("--arms", default="cargo,mbx,shim")
    parser.add_argument("--hub", action="store_true", help="also restore a third worktree through a loopback hub")
    parser.add_argument("--rustflags", help="RUSTFLAGS for every arm")
    parser.add_argument("--jobs", type=int, default=16)
    parser.add_argument("--keep", action="store_true", help="keep the scratch directory")
    args = parser.parse_args()
    if LINUX and not os.environ.get("VANGO_MBX_SCOPE"):
        os.environ["VANGO_MBX_SCOPE"] = "1"
        scope = ["systemd-run", "--user", "--scope", "--quiet", "--collect", "-p", "Delegate=yes", "--"]
        os.execvp(scope[0], [*scope, sys.executable, *sys.argv])
    bench = Bench(args)
    print(f"scratch {bench.scratch}", flush=True)
    try:
        bench.main()
    finally:
        bench.close()


if __name__ == "__main__":
    main()
