"""Measures what compiling a package's integration test targets as one crate would save over one crate each.

For each package, the `tests/*.rs` targets Cargo compiles with identical rustc arguments (but for the crate's
name, root, and hash) and whose roots hold nothing that changes meaning as a module (a crate-level inner
attribute, `crate::`, `extern crate`, `#[global_allocator]`, `#[macro_export]`, or `current_exe`) form a
group of two or more. The script compiles each target alone and the group as one generated crate root of
`#[path]` modules, with Cargo's own arguments, in rotating rounds. Each compile links through a wrapper that
times the linker apart from rustc and sums the crate's own objects on the link line, the part a
`vango test` unified link (which links the targets' objects into one binary) still repeats per target. Then
it runs each binary and the coalesced one, checks the coalesced `--list` is every target's list behind its
module prefix, and reports the medians of summed user and system CPU.

Corpora: `moq`, at `moq.toml`'s build_rev with `corpus.toml`'s test packages, and `tokio`, the release moq's `Cargo.lock` takes,
resolved against crates.io as of a fixed publish time since tokio commits no lockfile.

Usage: python3 -I test_coalescing.py {moq|tokio} [ROUNDS] (default 7 rounds), in the rust2 dev shell through
`quest gate`. Work and the report land in .tmp/test-coalescing/<corpus>/package-cwd; a rerun resumes the rounds already
done there, so delete it to start over.
"""

import hashlib
import json
import os
import re
import resource
import statistics
import subprocess
import sys
import tomllib
from pathlib import Path

BENCH = Path(__file__).resolve().parent
# Longer than any target's suite takes; a run past it hung.
RUN_BOUND = 600
ROOT = BENCH.parent.parent

TOKIO = {
    "git": "https://github.com/tokio-rs/tokio",
    "rev": "b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8",  # tokio-1.54.1
    "publish_time": "2026-12-13T00:00:00Z",
    "lock_sha256": "a0db0b740bcb622b499676fdf01d565dd6e4ec72fa6d1ed5d9d6a4a36e6980e7",
    # The feature set tokio's own CI tests with; without it most targets compile to an empty harness.
    "cargo": ["--package=tokio", "--features=full"],
    "exclude": {},
}

# Inner attributes that mean the same on a module as on a crate root.
MODULE_ATTRS = {"cfg", "allow", "warn", "deny", "forbid", "expect", "doc"}
BLOCKERS = {
    "crate::": re.compile(r"\bcrate::"),
    "extern crate": re.compile(r"\bextern\s+crate\b"),
    "#[global_allocator]": re.compile(r"#\[\s*global_allocator\s*\]"),
    "#[macro_export]": re.compile(r"#\[\s*macro_export\b"),
    "current_exe": re.compile(r"\bcurrent_exe\b"),
}


def corpus(name: str) -> dict:
    if name == "tokio":
        return TOKIO
    if name != "moq":
        sys.exit(f"unknown corpus {name}")
    spec = next(c for c in tomllib.loads((BENCH / "corpus.toml").read_text())["corpus"] if c["name"] == "moq")
    return {
        "git": spec["git"],
        "rev": tomllib.loads((ROOT / "moq.toml").read_text())["build_rev"],
        # corpus.toml's test packages; its `--profile` is nextest's, not Cargo's.
        "cargo": [arg for arg in spec["test"] if arg.startswith("--package=")],
        # test_env::Env::isolate relaunches the test binary by exact test name.
        "exclude": {("kio-macros", "ui"): "relaunches itself through test_env::Env::isolate"},
    }


def cpu() -> float:
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def wrap(args: list[str]) -> None:
    """RUSTC_WRAPPER: records each `--test` compile's arguments and Cargo metadata, then runs rustc."""
    if "--test" in args:
        name = args[args.index("--crate-name") + 1]
        # A resumed run needs the new shell's temporary directory. Never persist the shell's secrets.
        env = {k: v for k, v in os.environ.items() if k.startswith(("CARGO_PKG_", "CARGO_MANIFEST_")) or k in {"CARGO_TARGET_TMPDIR", "CARGO_CRATE_NAME", "OUT_DIR"}}
        record = {"cwd": os.getcwd(), "rustc": args[0], "args": args[1:], "env": env}
        log = Path(os.environ["COALESCE_LOG"]) / f"{os.environ['CARGO_PKG_NAME']}-{name}.json"
        log.write_text(json.dumps(record))
    os.execvp(args[0], args)


def link(args: list[str]) -> None:
    """Linker wrapper: runs the real linker and records its CPU, apart from this interpreter's, and the bytes
    of the crate's own objects it was handed."""
    own = sum(Path(arg).stat().st_size for arg in args if arg.endswith(".rcgu.o"))
    status = subprocess.run([os.environ["COALESCE_LINKER"], *args]).returncode
    me = resource.getrusage(resource.RUSAGE_SELF)
    with open(os.environ["COALESCE_LINK_LOG"], "a") as log:
        log.write(json.dumps({"link": cpu(), "self": me.ru_utime + me.ru_stime, "objects": own}) + "\n")
    sys.exit(status)


def checkout(spec: dict, src: Path) -> None:
    if not src.exists():
        subprocess.run(["git", "clone", "-q", "--no-checkout", spec["git"], str(src)], check=True)
    subprocess.run(["git", "-C", str(src), "-c", "advice.detachedHead=false", "checkout", "-q", "--force", spec["rev"]], check=True)
    subprocess.run(["git", "-C", str(src), "clean", "-qfdx", "-e", "target"], check=True)
    if "publish_time" in spec:
        env = {**os.environ, "RUSTC_BOOTSTRAP": "1"}
        subprocess.run(["cargo", "generate-lockfile", "-q", "-Zunstable-options", "--publish-time", spec["publish_time"]], cwd=src, env=env, check=True)
        digest = hashlib.sha256((src / "Cargo.lock").read_bytes()).hexdigest()
        if digest != spec["lock_sha256"]:
            sys.exit(f"{spec['git']}'s resolution drifted (Cargo.lock {digest}): a crate was yanked; repin")


def identity(args: list[str]) -> list[str]:
    """The arguments with the crate's name, root, hash, and output directory blanked."""
    out, skip = [], False
    for arg in args:
        if skip:
            skip = False
            out.append("_")
        elif arg in ("--crate-name", "--out-dir"):
            out.append(arg)
            skip = True
        elif arg.endswith(".rs") or re.match(r"(metadata|extra-filename)=", arg):
            out.append("_")
        else:
            out.append(arg)
    return out


def sources(record: dict) -> list[Path]:
    """The package's own source files the target's compile read, from Cargo's dep-info."""
    args = record["args"]
    name = args[args.index("--crate-name") + 1]
    suffix = next(a.removeprefix("extra-filename=") for a in args if a.startswith("extra-filename="))
    depinfo = Path(args[args.index("--out-dir") + 1]) / f"{name}{suffix}.d"
    package = Path(record["env"]["CARGO_MANIFEST_DIR"])
    found = {Path(record["cwd"]) / line.split(":")[0] for line in depinfo.read_text().splitlines() if line.endswith(":") and line.endswith(".rs:")}
    return sorted(path for path in found if path.is_relative_to(package))


def blockers(root: Path, files: list[Path]) -> list[str]:
    """What keeps a target from compiling as a module: a crate-level inner attribute in its root, or a
    construct anywhere in it that means something else under another crate root."""
    found = [f"#![{a}]" for a in re.findall(r"#!\[\s*([A-Za-z_][\w:]*)", root.read_text()) if a not in MODULE_ATTRS]
    for name, pattern in BLOCKERS.items():
        hits = [path.name for path in files if pattern.search(path.read_text())]
        if hits:
            found.append(f"{name} in {', '.join(hits[:3])}{', ...' if len(hits) > 3 else ''}")
    return found


def command(record: dict, root: Path, crate: str, out: Path, linker: str) -> list[str]:
    """Cargo's command line for the target, built from another target's record, into `out` through the
    linker wrapper."""
    args, skip = [], None
    for arg in record["args"]:
        if skip:
            args.append(skip)
            skip = None
        elif arg == "--crate-name":
            args.append(arg)
            skip = crate
        elif arg == "--out-dir":
            args.append(arg)
            skip = str(out)
        elif arg.endswith(".rs"):
            args.append(str(root))
        elif arg.startswith("metadata="):
            args.append(f"metadata={crate}")
        elif arg.startswith("extra-filename="):
            args.append("extra-filename=")
        elif arg.startswith("linker="):
            args[-1:] = []
        elif arg.startswith(("--error-format", "--json")):
            continue
        else:
            args.append(arg)
    return [*args, "-C", f"linker={linker}"]


def tests(binary: Path, cwd: str, env: dict) -> list[str]:
    listing = subprocess.check_output([str(binary), "--list", "--format=terse"], cwd=cwd, env=env, text=True)
    return sorted(line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test"))


def rustc(program: str, args: list[str], cwd: str, env: dict, scratch: Path) -> None:
    log = scratch / "rustc.log"
    with open(log, "w") as stderr:
        if subprocess.run([program, *args], cwd=cwd, env=env, stdout=stderr, stderr=stderr).returncode:
            sys.exit(f"rustc failed; see {log}")


def run(binary: Path, cwd: str, env: dict, args: tuple[str, ...] = ()) -> dict[str, str]:
    """Each test's outcome, as libtest prints it; a binary that outlives the bound reports the tests it
    finished."""
    try:
        done = subprocess.run([str(binary), *args], cwd=cwd, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=RUN_BOUND)
        output = done.stdout
    except subprocess.TimeoutExpired as hung:
        output = (hung.stdout or b"").decode()
    return dict(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", output, re.MULTILINE))


def main() -> None:
    if sys.argv[1] == "wrap":
        return wrap(sys.argv[2:])
    if sys.argv[1] == "link":
        return link(sys.argv[2:])
    name = sys.argv[1]
    rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 7
    spec = corpus(name)
    scratch = ROOT / ".tmp" / "test-coalescing" / name / "package-cwd"
    src, out = scratch / "src", scratch / "out"
    # Records live in the target directory, so a fresh target Cargo skips keeps the record of its compile.
    logs = scratch / "target" / "coalesce-records"
    logs.mkdir(parents=True, exist_ok=True)
    out.mkdir(exist_ok=True)
    checkout(spec, src)

    script = Path(__file__).resolve()
    python = sys.executable
    # The linker wrapper is named `cc` so rustc infers the same linker flavor.
    (scratch / "bin").mkdir(exist_ok=True)
    for role, shim in (("wrap", scratch / "wrap"), ("link", scratch / "bin" / "cc")):
        shim.write_text(f'#!/bin/sh\nexec "{python}" -I "{script}" {role} "$@"\n')
        shim.chmod(0o755)
    env = {k: v for k, v in os.environ.items() if not re.match(r"(CARGO|RUSTC|RUSTFLAGS|RUSTDOC)", k)}
    env |= {"CARGO_INCREMENTAL": "0", "RUSTC_WRAPPER": str(scratch / "wrap"), "COALESCE_LOG": str(logs), "CARGO_TARGET_DIR": str(scratch / "target")}
    subprocess.run(["cargo", "test", "--locked", "--no-run", "-q", *spec["cargo"]], cwd=src, env=env, check=True)

    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version=1", "--no-deps"], cwd=src))
    groups, excluded = {}, []
    for package in metadata["packages"]:
        for target in package["targets"]:
            log = logs / f"{package['name']}-{target['name'].replace('-', '_')}.json"
            if target["kind"] != ["test"] or not log.exists():
                continue
            record = json.loads(log.read_text())
            reasons = blockers(Path(target["src_path"]), sources(record))
            if (package["name"], target["name"]) in spec["exclude"]:
                reasons.append(spec["exclude"][(package["name"], target["name"])])
            if reasons:
                excluded.append((package["name"], target["name"], reasons))
                continue
            key = (package["name"], json.dumps(identity(record["args"])))
            groups.setdefault(key, []).append((target["name"].replace("-", "_"), Path(target["src_path"]), record))
    groups = {key: members for key, members in groups.items() if len(members) > 1}

    report = [f"# Test coalescing on {name} at {spec['rev']}", ""]
    report += [f"- excluded `{p}/{t}`: {', '.join(r)}" for p, t, r in excluded]
    linker_log = scratch / "links.jsonl"
    for (package, _), members in groups.items():
        record = members[0][2]
        # Cargo compiles from the workspace root but runs tests from the package root.
        package_dir = record["env"]["CARGO_MANIFEST_DIR"]
        replay = {**env, **record["env"]}
        root = scratch / f"{package}.rs"
        root.write_text("".join(f'#[path = "{path}"]\nmod {crate};\n' for crate, path, _ in members))
        crate = "coalesced_" + package.replace("-", "_")
        units = [*members, (crate, root, record)]
        linker = next((a.removeprefix("linker=") for a in record["args"] if a.startswith("linker=")), "cc")
        # Each finished round is kept, so a rerun after an interruption resumes rather than restarts.
        progress = scratch / f"{package}.rounds.jsonl"
        saved = [json.loads(line) for line in progress.read_text().splitlines()] if progress.exists() else []
        saved = [done for done in saved if done["members"] == [c for c, _, _ in members]]
        rows, outcomes = [done["row"] for done in saved], {}
        for done in saved:
            for arm, test, outcome in done["outcomes"]:
                outcomes.setdefault((arm, test), set()).add(outcome)
        for i in range(len(rows), rounds):
            row, seen = {}, []
            for name_, path, _ in units[i % len(units):] + units[:i % len(units)]:
                renv = {**replay, "CARGO_CRATE_NAME": name_, "COALESCE_LINKER": linker, "COALESCE_LINK_LOG": str(linker_log)}
                full = command(record, path, name_, out, str(scratch / "bin" / "cc"))
                check = ["--emit=metadata" if a.startswith("--emit=") else a for a in full]
                start = cpu()
                rustc(record["rustc"], check, record["cwd"], renv, scratch)
                frontend = cpu() - start
                linker_log.unlink(missing_ok=True)
                start = cpu()
                rustc(record["rustc"], full, record["cwd"], renv, scratch)
                total = cpu() - start
                [linked] = [json.loads(line) for line in linker_log.read_text().splitlines()]
                start = cpu()
                results = run(out / name_, package_dir, replay)
                ran = cpu() - start
                compile_ = total - linked["link"] - linked["self"]
                row[name_] = {"frontend": frontend, "backend": compile_ - frontend, "compile": compile_, "link": linked["link"], "objects": linked["objects"], "run": ran}
                prefix = "" if name_ == crate else f"{name_}::"
                arm = "coalesced" if name_ == crate else "separate"
                for test, outcome in results.items():
                    outcomes.setdefault((arm, prefix + test), set()).add(outcome)
                    seen.append((arm, prefix + test, outcome))
            rows.append(row)
            with open(progress, "a") as log:
                log.write(json.dumps({"members": [c for c, _, _ in members], "row": row, "outcomes": seen}) + "\n")
            sums = {m: [round(sum(row[c][m] for c, _, _ in members), 3), round(row[crate][m], 3)] for m in ("compile", "link", "run")}
            print(f"{package} round {i + 1}: [separate, coalesced] {json.dumps(sums)}", flush=True)

        separate = [c for c, _, _ in members]
        expected = sorted(f"{c}::{t}" for c in separate for t in tests(out / c, package_dir, replay))
        listed = tests(out / crate, package_dir, replay)
        empty = [c for c in separate if not tests(out / c, package_dir, replay)]

        def median(metric: str, names: list[str]) -> float:
            return statistics.median(sum(row[n][metric] for n in names) for row in rows)

        def bad(arm: str) -> set[str]:
            return {t for (a, t), seen in outcomes.items() if a == arm and seen - {"ok", "ignored"}}

        # A test that fails only coalesced and passes there alone failed from sharing the process.
        only = sorted(bad("coalesced") - bad("separate"))
        missing = sorted(t for t in expected if ("coalesced", t) not in outcomes)
        alone = [t for t in only if run(out / crate, package_dir, replay, ["--exact", t]).get(t) == "ok"]
        report += ["", f"## {package}: {len(separate)} targets, {len(expected)} tests", ""]
        report += [f"Targets: {', '.join(separate)}.", ""]
        if empty:
            fixed = statistics.median(statistics.median(row[c]["compile"] for row in rows) for c in empty)
            report += [f"{len(empty)} compile to an empty harness under these features, at a median {fixed * 1000:.0f} ms each: {', '.join(empty)}.", ""]
        report += [f"Median of {rounds} rotating rounds, summed user and system CPU; compile excludes the linker and backend is compile less frontend (`--emit=metadata`).", ""]
        report += ["| | separate | coalesced | saved |", "|---|---:|---:|---:|"]
        for metric, unit, scale in (("compile", "CPU-s", 1), ("frontend", "CPU-s", 1), ("backend", "CPU-s", 1), ("link", "CPU-s", 1), ("run", "CPU-s", 1), ("objects", "MiB", 1 / 2**20)):
            a, b = median(metric, separate) * scale, median(metric, [crate]) * scale
            report.append(f"| {metric} | {a:.3f} {unit} | {b:.3f} {unit} | {a - b:.3f} ({(a - b) / a:.0%}) |")
        report += ["", f"`--list` parity: {'match' if listed == expected else 'MISMATCH'}; {len(listed)} coalesced, {len(expected)} separate.", ""]
        report += [f"Tests failing in some separate round: {len(bad('separate'))}; in some coalesced round: {len(bad('coalesced'))}; never reported by a coalesced run (hang or abort): {len(missing)}."]
        report += [f"Failing only coalesced: {len(only)}, of which {len(alone)} pass alone in the coalesced binary: {', '.join(alone) or 'none'}."]
        report += [f"Failing only coalesced and alone too: {', '.join(sorted(set(only) - set(alone))) or 'none'}."]
        (scratch / f"{package}.json").write_text(json.dumps({"members": separate, "rows": rows, "only": only, "alone": alone, "missing": missing}))
    if not groups:
        report += ["", "No package has two coalescible targets."]
    (scratch / "report.md").write_text("\n".join(report) + "\n")
    print("\n".join(report))


if __name__ == "__main__":
    main()
