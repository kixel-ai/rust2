#!/usr/bin/env python3
"""Measure rust2-ffi's dev build and export with std's collections and with the erased ones.

usage: lite/collections/bench/ffi.py [--rounds N]

rust2-ffi names its maps through rust2-collections, whose root re-exports std's types when
the crate compiles without debug assertions. So one source builds both variants: the erased
one in the dev profile as it stands, and std's with
`--config profile.dev.package.rust2-collections.debug-assertions=false`, which no other
package's build sees. Each round, alternating the variants, it

- rebuilds rust2-ffi alone (its main.rs touched) in the dev profile, at the opt-level the
  root Cargo.toml gives it, counting the retired user-space instructions of cargo and rustc;
- exports the api fixture into a fresh directory, so no reuse stamp (ffi/src/reuse.rs, keyed
  on the executable's bytes) skips generation, counting the export's instructions, its
  fixture check warm in target/rust2-ffi.

Run it from the repository root in the dev shell, with `perf` on PATH (`nix shell
nixpkgs#perf`), under `quest gate` on a shared host. It runs the toolchain's cargo directly,
without mbx's shim or any RUSTC_WRAPPER, so every build compiles.
"""

import argparse
import os
import shutil
import statistics
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / ".tmp/bench-collections"
STD = ["--config", "profile.dev.package.rust2-collections.debug-assertions=false"]
VARIANTS = {"std": STD, "erased": []}


def env():
    toolchain = os.environ.get("RUST2_TS_TOOLCHAIN")
    if not toolchain:
        sys.exit("RUST2_TS_TOOLCHAIN is unset: run this in the dev shell")
    out = {k: v for k, v in os.environ.items() if k not in ("CARGO", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER")}
    out["PATH"] = f"{toolchain}/bin:{out['PATH']}"
    out["RUST2_STD"] = str(ROOT / "ffi/runtime/std")
    return out


def instructions(cmd, cwd, environ):
    """The user-space instructions `cmd` and its children retire."""
    stat = WORK / "stat.csv"
    done = subprocess.run(
        ["perf", "stat", "-x,", "-e", "instructions:u", "-o", str(stat), "--", *cmd],
        cwd=cwd,
        env=environ,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    if done.returncode:
        sys.exit(f"{' '.join(cmd)} failed:\n{done.stderr}")
    for line in stat.read_text().splitlines():
        fields = line.split(",")
        if len(fields) > 2 and fields[2].startswith("instructions"):
            return int(fields[0])
    sys.exit(f"no instruction count in {stat}")


def build(variant, environ):
    (ROOT / "ffi/src/main.rs").touch()
    cmd = ["cargo", "build", "--locked", "--bin", "rust2-ffi", *VARIANTS[variant]]
    count = instructions(cmd, ROOT, environ)
    binary = WORK / f"rust2-ffi-{variant}"
    shutil.copy2(ROOT / "target/debug/rust2-ffi", binary)
    return count, binary


def export(binary, environ):
    out = WORK / "out"
    shutil.rmtree(out, ignore_errors=True)
    cmd = [str(binary), "--manifest-path", "fixtures/api/Cargo.toml", "--out", str(out)]
    return instructions(cmd, ROOT / "ffi", environ)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--rounds", type=int, default=5)
    args = parser.parse_args()
    WORK.mkdir(parents=True, exist_ok=True)
    environ = env()
    # Warm both variants' dependencies and the fixture's check, uncounted.
    for variant in VARIANTS:
        export(build(variant, environ)[1], environ)
    results = {variant: {"build": [], "export": []} for variant in VARIANTS}
    for round in range(args.rounds):
        for variant in VARIANTS:
            count, binary = build(variant, environ)
            results[variant]["build"].append(count)
            results[variant]["export"].append(export(binary, environ))
            print(f"round {round} {variant}: build {count / 1e9:.2f}G export {results[variant]['export'][-1] / 1e9:.2f}G", flush=True)
    print("\nvariant  stage   median   min      max (G instructions)")
    for variant, stages in results.items():
        for stage, counts in stages.items():
            print(f"{variant:8} {stage:7} {statistics.median(counts) / 1e9:7.2f} {min(counts) / 1e9:7.2f} {max(counts) / 1e9:7.2f}")
    for stage in ("build", "export"):
        std, erased = (statistics.median(results[v][stage]) for v in VARIANTS)
        print(f"{stage}: {(erased - std) / std:+.1%}")
    total = [sum(statistics.median(results[v][s]) for s in ("build", "export")) for v in VARIANTS]
    print(f"build + one export: {(total[1] - total[0]) / total[0]:+.1%}")


if __name__ == "__main__":
    main()
