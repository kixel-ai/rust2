#!/usr/bin/env python3
"""Time a Rust edit until each route's consumer sees it: bench/generation/README.md.

Each route replays a private body edit and a public signature change on its own moq
checkout, at the revision its recipes pin, and times every stage from the edit until the
consumer prints the edited result. A run fails on any wrong result, and on a stale caller
of the old signature that still builds.
"""

import argparse
import json
import os
import re
import resource
import shutil
import statistics
import subprocess
import sys
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = ROOT / "bench/generation"
WORK = ROOT / ".work/generation"
OUT = ROOT / "target/generation"
# Both FFI exports, timed and verifying, build against the checkout's rust2-std, which crates.io
# may not hold yet.
STD = {"RUST2_STD": str(ROOT / "ffi/runtime/std")}
MOQ = "https://github.com/moq-dev/moq"
# What the glue's `libmoq.a` links against, as `--print=native-static-libs` names it.
NATIVE = (
    ["-framework", "Security", "-framework", "CoreFoundation", "-framework", "SystemConfiguration", "-framework", "CoreServices", "-liconv", "-lc", "-lm"]
    if sys.platform == "darwin"
    else ["-lpthread", "-ldl", "-lm"]
)


def pin(path, pattern):
    """The moq revision a recipe pins, read from its own file."""
    found = re.search(pattern, (ROOT / path).read_text())
    if not found:
        sys.exit(f"no moq revision in {path}")
    return found.group(1)


def load():
    return os.getloadavg()[0]


class Run:
    def __init__(self, results, incremental):
        self.results = results
        self.row = None
        env = dict(os.environ)
        for var in ("RUST2_TS_TOOLCHAIN", "RUST2_CARGO_SHIM"):
            if not env.get(var):
                sys.exit(f"{var} is unset: run this in the dev shell after `mbx setup`")
        # As the recipes' justfiles put it: mbx's Cargo shim ahead of the pinned nightly.
        env["PATH"] = f"{env['RUST2_CARGO_SHIM']}:{env['RUST2_TS_TOOLCHAIN']}/bin:{env['PATH']}"
        env.pop("CARGO", None)
        # The local compiler cache alone: a remote's latency and failures are not the edit's.
        for var in ("MBX_REMOTE_URL", "MBX_REMOTE_TOKEN_FILE"):
            env.pop(var, None)
        if incremental:
            # Stock cargo's default for workspace and path crates, which a host's config may turn off.
            env["CARGO_INCREMENTAL"] = "1"
        self.env = env

    def sh(self, *cmd, cwd=ROOT, check=True, capture=False, env=None):
        done = subprocess.run(
            [str(c) for c in cmd],
            cwd=cwd,
            env={**self.env, **(env or {})},
            stdout=subprocess.PIPE if capture else None,
            stderr=subprocess.PIPE if capture else None,
            text=True,
        )
        if check and done.returncode != 0:
            if capture:
                sys.stderr.write(done.stdout + done.stderr)
            sys.exit(f"failed ({done.returncode}): {' '.join(map(str, cmd))}")
        return done

    def binary(self, cwd, *args, env=None):
        """The executable `cargo build` builds in `cwd` with `args`, as its recipe's `cargo run` does."""
        built = self.sh("cargo", "build", "--locked", "--message-format=json-render-diagnostics", *args, cwd=cwd, env=env, capture=True)
        exes = [m["executable"] for m in map(json.loads, built.stdout.splitlines()) if m.get("reason") == "compiler-artifact" and m.get("executable")]
        if len(exes) != 1:
            sys.exit(f"cargo build in {cwd} built {len(exes)} executables, not one")
        # A copy: mbx collects a managed target directory, executables included, when its
        # disk runs short, which a run of many minutes can meet.
        exe = OUT / "bin" / Path(exes[0]).name
        exe.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(exes[0], exe)
        return exe

    def stage(self, name, *cmd, cwd=ROOT, env=None, capture=False):
        """Run one timed stage of the current row: wall and CPU seconds, and the load."""
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start, avg = time.monotonic(), load()
        done = self.sh(*cmd, cwd=cwd, env=env, capture=capture)
        wall = time.monotonic() - start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        cpu = (after.ru_utime - before.ru_utime) + (after.ru_stime - before.ru_stime)
        route, scenario, rnd = self.row
        line = f"{route}\t{scenario}\t{rnd}\t{name}\t{wall:.2f}\t{cpu:.2f}\t{(avg + load()) / 2:.1f}"
        print(line, flush=True)
        with self.results.open("a") as f:
            f.write(line + "\n")
        return done


def checkout(run, name, rev, url=MOQ):
    """A benchmark worktree at the pinned revision, reset to its sources."""
    base = WORK / url.rsplit("/", 1)[1]
    if not (base / ".git").exists():
        run.sh("git", "clone", "--quiet", "--filter=blob:none", url, base)
    tree = WORK / name
    if not tree.exists():
        if run.sh("git", "-C", base, "cat-file", "-e", f"{rev}^{{commit}}", check=False, capture=True).returncode:
            run.sh("git", "-C", base, "fetch", "--quiet", "origin", rev)
        run.sh("git", "-C", base, "worktree", "add", "--quiet", "--detach", tree, rev)
    run.sh("git", "-C", tree, "checkout", "--quiet", "--detach", rev)
    run.sh("git", "-C", tree, "checkout", "--quiet", "--", ".")
    return tree


class Ffi:
    """The stand-in's C export, its glue built in a cargo profile, and a C caller."""

    name = "ffi"
    rev = pin("ffi/justfile", r'moq_rev := "([0-9a-f]{40})"')
    edited = "rs/moq-net/src/stats.rs"

    def native(self, consumer):
        floor = "9" if consumer == "sig" else ""
        return f"stats::Traffic {{ broadcasts_started: 5, broadcasts_ended: 2, ..Default::default() }}.active_broadcasts({floor})"

    def __init__(self, run, profile):
        self.run, self.profile = run, profile
        self.name = f"ffi-{profile}"
        self.out = OUT / self.name
        self.facade = ROOT / "ffi/.work/moq-ffi"

    def tools(self):
        # A release build, as consumers run it, run apart from cargo as ffi/justfile's
        # exporter recipe runs it.
        self.exe = self.run.binary(ROOT / "ffi", "--release", "--bin", "rust2-ffi")
        # Beside it, where it finds the rustc it names cargo's.
        self.run.binary(ROOT / "driver", "--release", "--bin", "rust2-rustc")
        self.linker = []
        if sys.platform.startswith("linux"):
            libdir = self.run.sh("rustc", "--print", "target-libdir", capture=True).stdout.strip()
            self.linker = [f"-B{Path(libdir).parent / 'bin/gcc-ld'}", "-fuse-ld=lld"]

    def verifier(self):
        return self.exe, ROOT / "ffi"

    def clean(self, tree):
        for d in (self.out, self.facade / "target", tree / "target"):
            shutil.rmtree(d, ignore_errors=True)

    def lib(self):
        return self.out / "export/target" / ("release" if self.profile == "release" else "debug") / "libmoq.a"

    def generate(self, tree, consumer):
        r = self.run
        r.stage("standin", "just", "ffi", "standin", tree)
        r.stage("export", self.exe, *self.translate(tree, self.out), cwd=ROOT / "ffi", env=STD)
        profile = ["--release"] if self.profile == "release" else []
        r.stage("build", "cargo", "rustc", "--lib", "--crate-type", "staticlib", "--locked", "--quiet", *profile, "--manifest-path", self.out / "export/Cargo.toml")
        exe = self.out / "consumer"
        r.stage("link", "cc", *self.linker, "-std=c11", "-Wall", "-Werror", "-I", self.out / "export/include", HERE / f"consumers/{consumer}.c", self.lib(), *NATIVE, "-o", exe)
        return r.stage("run", exe, capture=True).stdout.strip()

    def translate(self, tree, out):
        # The export one level down, so the glue's paths up to the facade match the timed one's.
        return ["--manifest-path", self.facade / "Cargo.toml", "--out", out / "export"]

    def generated(self, out):
        export = out / "export"
        return {p.relative_to(export): p for p in export.rglob("*") if p.is_file() and "target" not in p.relative_to(export).parts[:1]}

    def stale(self):
        return self.run.sh("cc", "-fsyntax-only", "-std=c11", "-Werror", "-I", self.out / "export/include", HERE / "consumers/base.c", check=False, capture=True).returncode != 0


class Ts:
    """moq-net's codec through rust2-ts, type-checked with a TypeScript caller, run on Node."""

    name = "ts"
    rev = pin("ts/fixtures/model/Cargo.toml", r'moq-net = \{[^\n]*\brev = "([0-9a-f]{40})"')
    edited = "rs/moq-net/src/coding/varint.rs"

    def native(self, consumer):
        args = "-2, 63" if consumer == "sig" else "-2"
        return f"coding::varint::zigzag({args})"

    def __init__(self, run):
        self.run = run
        self.out = OUT / "ts"

    def tools(self):
        # A release build, as consumers run it.
        self.exe = self.run.binary(ROOT / "ts", "--release", "--bin", "rust2-ts")

    def verifier(self):
        # From ts/, as its recipe runs, which resolves a relative RUST2_TS_SYSROOT.
        return self.exe, ROOT / "ts"

    def clean(self, tree):
        for d in (self.out, tree / "target"):
            shutil.rmtree(d, ignore_errors=True)

    def generate(self, tree, consumer):
        r, out = self.run, self.out
        for f in ("consumer.ts", "stale.ts"):
            (out / f).unlink(missing_ok=True)
        r.stage("translate", self.exe, *self.translate(tree, out), cwd=ROOT / "ts")
        (out / "tsconfig.json").write_text(f'{{ "extends": "{ROOT}/ts/runtime/tsconfig.json", "files": [], "include": ["**/*.ts"] }}\n')
        shutil.copy(HERE / f"consumers/{consumer}.ts", out / "consumer.ts")
        r.stage("tsc", "tsc", "-p", out)
        return r.stage("run", "node", out / "consumer.ts", capture=True).stdout.strip()

    def translate(self, tree, out):
        return ["--config", ROOT / "ts/moq/ts.toml", "--manifest-path", tree / "rs/moq-net/Cargo.toml", "--out", out]

    def generated(self, out):
        return {p.relative_to(out): p for p in out.rglob("*.ts*") if p.name not in ("consumer.ts", "stale.ts")}

    def stale(self):
        shutil.copy(HERE / "consumers/base.ts", self.out / "stale.ts")
        failed = self.run.sh("tsc", "-p", self.out, check=False, capture=True).returncode != 0
        (self.out / "stale.ts").unlink()
        return failed


class Lean:
    """moq-net's route algebra through rust2-lean, checked by Lean, with a Lean caller."""

    name = "lean"
    rev = pin("driver/lean/compare/moq.sh", r"\nrev=([0-9a-f]{40})")
    edited = "rs/moq-net/src/route/relay.rs"
    # moq.sh's roots, which the route proof binds.
    roots = (
        [f"crate::route::relay::{f}" for f in ("Offer", "Here", "order", "Claim", "claim_order", "precedence", "floor_of", "debounce")]
        + [f"crate::path::Path::{f}" for f in ("head", "has_prefix", "is_empty")]
        + [f"kio::clock::instant::Instant::{f}" for f in ("checked_add", "checked_sub", "saturating_add", "saturating_sub", "checked_duration_since", "saturating_duration_since", "duration_since", "sub")]
    )
    modules = ["Rust", "Kio", "MoqPattern", "MoqNet"]

    def native(self, consumer):
        hops = ", 7" if consumer == "sig" else ""
        return (
            f'format!("{{}} {{}}", route::relay::debounce(std::time::Duration::from_secs(1){hops}).as_secs(), '
            'kio::clock::Instant::ZERO.duration_since(kio::clock::Instant::ZERO).as_secs())'
        )

    def dependency(self, tree):
        # Edit the workspace's kio in place, or check out its pin outside Cargo's git cache.
        manifest = tree / "Cargo.toml"
        kio = tomllib.loads(manifest.read_text())["workspace"]["dependencies"]["kio"]
        if "path" in kio:
            return tree, kio["path"]
        dep = checkout(self.run, "lean-kio", kio["rev"], kio["git"])
        with manifest.open("a") as f:
            f.write(f'\n[patch."{kio["git"]}".kio]\npath = "../{dep.name}"\n')
        self.run.sh("cargo", "update", "--workspace", cwd=tree)
        return dep, ""

    def __init__(self, run, reuse):
        self.run, self.reuse = run, reuse
        self.out = OUT / "lean/out"
        # Lean comes from the flake's lean shell, which this one lacks.
        found = run.sh("nix", "develop", f"{ROOT}#lean", "--command", "bash", "-c", "command -v lean", capture=True)
        self.lean = found.stdout.strip()

    def tools(self):
        self.run.sh("just", "driver", "lean", "--help", capture=True)

    def verifier(self):
        # From the repository root, where the `[no-cd]` recipe runs.
        self.run.binary(ROOT / "driver", "--release", "--bin", "rust2-rustc")
        return self.run.binary(ROOT / "driver", "--release", "--package", "rust2-lean"), ROOT

    def clean(self, tree):
        for d in (self.out.parent, tree / "target"):
            shutil.rmtree(d, ignore_errors=True)

    def generate(self, tree, consumer):
        r, out = self.run, self.out
        r.stage("translate", "just", "driver", "lean", *self.translate(tree, out))
        if self.reuse:
            shutil.copy(ROOT / "driver/lean/compare/lakefile.toml", out.parent)
            r.stage("check modules", Path(self.lean).with_name("lake"), "build", "Translation", cwd=out.parent)
        else:
            for m in self.modules:
                r.stage(f"check {m}", self.lean, "-o", f"{m}.olean", f"{m}.lean", cwd=out, env=self.lean_env())
        shutil.copy(HERE / f"consumers/{consumer.capitalize()}.lean", out / "Consumer.lean")
        return r.stage("run", self.lean, "--run", "Consumer.lean", cwd=out, env=self.lean_env(), capture=True).stdout.strip()

    def lean_env(self):
        lib = self.out.parent / ".lake/build/lib/lean" if self.reuse else self.out
        return {"LEAN_PATH": str(lib)}

    def translate(self, tree, out):
        starts = [a for root in self.roots for a in ("--start-from", root)]
        return ["--out", out, "--manifest-path", tree / "rs/moq-net/Cargo.toml", *starts]

    def generated(self, out):
        return {p.relative_to(out): p for p in out.glob("*.lean") if p.name not in ("Consumer.lean", "Stale.lean")}

    def stale(self):
        shutil.copy(HERE / "consumers/Base.lean", self.out / "Stale.lean")
        return self.run.sh(self.lean, "Stale.lean", cwd=self.out, env=self.lean_env(), check=False, capture=True).returncode != 0


def verify(run, route, tree, verifier):
    """Fail unless the warm output equals a translation from an emptied target directory."""
    out, target = OUT / f"{route.name}-clean", OUT / f"{route.name}-clean-target"
    for d in (out, target):
        shutil.rmtree(d, ignore_errors=True)
    # The translator the timed run built, so the empty target directory empties only
    # the analyzed crate's build; its library path holds the nightly's rustc_driver.
    sysroot = run.sh("rustc", "--print", "sysroot", capture=True).stdout.strip()
    env = {"CARGO_TARGET_DIR": str(target), "LD_LIBRARY_PATH": f"{sysroot}/lib", **STD}
    exe, cwd = verifier
    run.sh(exe, *route.translate(tree, out), cwd=cwd, env=env, capture=True)
    warm, clean = route.generated(route.out), route.generated(out)
    for name in sorted(warm.keys() | clean.keys()):
        if name not in warm or name not in clean or warm[name].read_bytes() != clean[name].read_bytes():
            sys.exit(f"{route.name}: {name} differs between {route.out} and the clean output in {out}")


def native_result(run, route, tree, consumer):
    """Run the same call in the edited crate, including crate-private functions."""
    net = tree / "rs/moq-net"
    main = net / "src/main.rs"
    # A sibling crate root sees lib.rs's modules at the same paths. Keep its binary
    # and Cargo fingerprints out of the timed build, including the next null edit.
    file = main.open("x")
    try:
        with file:
            file.write((net / "src/lib.rs").read_text())
            file.write(f'\nfn main() {{ println!("{{}}", {route.native(consumer)}); }}\n')
        env = {"CARGO_TARGET_DIR": str(OUT / f"{route.name}-native")}
        return run.sh("cargo", "run", "--quiet", "--locked", "--bin", "moq-net", cwd=net, env=env, capture=True).stdout.strip()
    finally:
        main.unlink()


def bench(run, route, rounds, check):
    tree = checkout(run, route.name.split("-")[0], route.rev)
    dep = route.dependency(tree) if isinstance(route, Lean) else None
    route.tools()
    verifier = route.verifier() if check else None
    baseline = None

    def scenario(name, rnd, edit=None, consumer="base"):
        # A null run reruns what the last one generated from the same sources.
        if name != "null":
            if name in ("dep", "undep"):
                repo, prefix = dep
                paths = Path(prefix) / "src"
                edited = paths / "clock/instant.rs"
            else:
                # Only moq-net, which every other edit patches, so an in-tree kio keeps its
                # last dependency edit and no later scenario rebuilds it.
                repo, prefix, paths, edited = tree, "", "rs/moq-net", route.edited
            run.sh("git", "-C", repo, "checkout", "--quiet", "--", paths)
            if edit:
                run.sh("git", "-C", repo, "apply", f"--directory={prefix}", HERE / f"edits/{route.name.split('-')[0]}-{edit}.patch")
            # A comment no earlier run wrote, so no cache serves a state an earlier round built.
            with (repo / edited).open("a") as f:
                f.write(f"// generation bench: {name} {rnd} {time.time_ns()}\n")
        run.row = (route.name, name, rnd)
        got = route.generate(tree, consumer)
        want = native_result(run, route, tree, consumer)
        if got != want:
            sys.exit(f"{route.name} {name}: the consumer printed {got!r}, native Rust printed {want!r}")
        if edit in ("body", "dep") and want == baseline:
            sys.exit(f"{route.name} {name}: the edit did not change the native result {want!r}")
        if edit is None and baseline is not None and want != baseline:
            sys.exit(f"{route.name} {name}: native Rust printed {want!r} after restoring {baseline!r}")
        if edit == "sig" and not route.stale():
            sys.exit(f"{route.name} {name}: a caller of the old signature still builds")
        if check and name != "cold":
            verify(run, route, tree, verifier)
        return want

    route.clean(tree)
    baseline = scenario("cold", 1)
    for rnd in range(1, rounds + 1):
        scenario("null", rnd)
        scenario("body", rnd, "body")
        scenario("unbody", rnd)
        scenario("sig", rnd, "sig", "sig")
        scenario("unsig", rnd)
        if dep:
            scenario("dep", rnd, "dep")
            scenario("undep", rnd)
    if dep and dep[0] != tree:
        run.sh("git", "-C", dep[0], "checkout", "--quiet", "--", ".")
    run.sh("git", "-C", tree, "checkout", "--quiet", "--", ".")


def report(results):
    """Median wall and CPU seconds per route, scenario, and stage, and each scenario's total."""
    rows = [line.split("\t") for line in results.read_text().splitlines()]
    totals, stages = {}, {}
    for route, scenario, rnd, stage, wall, cpu, avg in rows:
        stages.setdefault((route, scenario, stage), []).append((float(wall), float(cpu), float(avg)))
        t = totals.setdefault((route, scenario, rnd), [0.0, 0.0, []])
        t[0] += float(wall)
        t[1] += float(cpu)
        t[2].append(float(avg))
    print("| route | scenario | stage | wall s | CPU s | load |\n|---|---|---|---|---|---|")
    for (route, scenario, stage), xs in stages.items():
        print(f"| {route} | {scenario} | {stage} | {statistics.median(x[0] for x in xs):.2f} | {statistics.median(x[1] for x in xs):.2f} | {statistics.median(x[2] for x in xs):.0f} |")
    print("\n| route | scenario | wall s | CPU s | rounds |\n|---|---|---|---|---|")
    grouped = {}
    for (route, scenario, _), t in totals.items():
        grouped.setdefault((route, scenario), []).append(t)
    for (route, scenario), ts in grouped.items():
        print(f"| {route} | {scenario} | {statistics.median(t[0] for t in ts):.2f} | {statistics.median(t[1] for t in ts):.2f} | {len(ts)} |")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--route", action="append", choices=["ffi-dev", "ffi-release", "ts", "lean"], help="the routes to run, all but ffi-release by default")
    p.add_argument("--rounds", type=int, default=3, help="warm rounds after the cold one")
    p.add_argument("--results", type=Path, default=OUT / "results.tsv", help="where to write each stage's times")
    p.add_argument("--incremental", action="store_true", help="compile with CARGO_INCREMENTAL=1, stock cargo's default for the edited crates")
    p.add_argument("--lean-reuse", action=argparse.BooleanOptionalAction, default=True, help="let Lake reuse unchanged modules (default)")
    p.add_argument("--verify", action="store_true", help="after each warm run, fail unless its output equals a clean translation's or export's")
    p.add_argument("--report", type=Path, help="print the tables of an earlier run's results.tsv and exit")
    args = p.parse_args()
    if args.report:
        return report(args.report)
    OUT.mkdir(parents=True, exist_ok=True)
    results = args.results
    results.parent.mkdir(parents=True, exist_ok=True)
    results.write_text("")
    run = Run(results, args.incremental)
    # ffi-release's fat LTO build takes minutes an edit, so only --route ffi-release runs it.
    for name in args.route or ["ffi-dev", "ts", "lean"]:
        route = {"ffi-dev": lambda: Ffi(run, "dev"), "ffi-release": lambda: Ffi(run, "release"), "ts": lambda: Ts(run), "lean": lambda: Lean(run, args.lean_reuse)}[name]()
        bench(run, route, args.rounds, args.verify)
    report(results)


if __name__ == "__main__":
    main()
