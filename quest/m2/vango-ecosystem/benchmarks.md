# [S] Benchmark vango and vango-shim on pinned tokio and quinn corpora

## Goal

Add pinned external-ecosystem corpora (`tokio` and `quinn`) to [bench/build/vango.sh](/bench/build/vango.sh) and record reproducible baselines in [bench/build/README.md](/bench/build/README.md) comparing stock Cargo, Cargo + `vango-shim`, and `vango` across cold build, warm restore, cross-root `vango`-to-`vango` reuse, no-op rebuild, single-crate edit, and full test execution with verified test-outcome parity.

Non-goals: tuning `tokio` or `quinn` source code, measuring `vango` <-> Cargo cross-driver cache hits (the two drivers intentionally keep distinct `-C metadata` and profile defaults), or running external-ecosystem benchmarks in merge-queue CI on every PR (keep them opt-in in `bench/build/vango.sh`, like `rind`).

## Plan

- **Pinned corpora (`bench/build/vango.sh`, `bench/build/vango-opt.sh`):**
  - Add `tokio` (pinned release, `--features full`, exercising ~187 integration test targets, lockfile-less fetch, and cross-target test scheduling) and `quinn` (pinned release, exercising C/TLS `-sys` crates like `aws-lc-sys`/`ring`, native build scripts, and network/timer tests under `vango test --host`).
  - Pin exact commits and verified lockfile digests so runs remain reproducible and comparable across changes.
- **Measured matrix:**
  - Compare (1) stock `cargo test --no-run` / `cargo test`, (2) Cargo + `vango-shim`, and (3) `vango` (using `--host` for `tokio`/`quinn` timer/network suites) across:
    - Cold build (empty target + empty daemon) and warm daemon restore (wiped target),
    - Cross-root `vango`-to-`vango` reuse across different checkout and `CARGO_HOME` paths on matching toolchains,
    - No-op rebuild and single-crate body edit,
    - Full `test-run` wall time, CPU-s, and retired instructions, checking 100% test-outcome parity via [vango-parity.py](/bench/build/vango-parity.py).
- **Document results:** record the full table, hardware/host notes, and any remaining bottlenecks discovered on `tokio` and `quinn` in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - `bench/build/vango.sh` reads Linux perf counters in the `build-experiments` Nix dev shell

## Required

- [Unify vango and vango-shim on one shared caching and execution core](/quest/m1/vango/unify-cache-core.md) - enables C/C++ caching in `vango` (`quinn`'s `-sys` deps) and cross-root `vango`-to-`vango` cache hits
- [Parallelize vango test targets, fix verdict env keys, and add --host mode](/quest/m1/vango/parallel-tests-and-verdicts.md) - provides cross-target test parallelism (`tokio`'s 187 targets) and `--host` mode
- [Fix verified Cargo manifest, feature, lint, and config bugs in vango-graph and vango](/quest/m2/vango-ecosystem/cargo-graph-fixes.md) - unblocks feature/config resolution on `tokio` and `quinn`
- [Add Cargo CLI target selectors, subcommands, and lockfile-less fetch handoff](/quest/m2/vango-ecosystem/cli-and-fetch.md) - unblocks lockfile-less fetching and target selection on `tokio` and `quinn`
