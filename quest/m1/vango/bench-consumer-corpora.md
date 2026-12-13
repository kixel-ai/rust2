# [S] Add rind and local moq.pro corpora to vango build benchmarks

## Goal

Extend `bench/build/vango.sh` with a pinned public `kixel-ai/rind` corpus (exercising `--profile test-fast` and pure-Rust crypto builds) and an opt-in local-checkout `moq.pro` (`rs/api`) corpus (passed via local path/env, never cloned on public CI), while keeping the pinned `moq` baseline untouched for historical comparability.

Non-goals: bumping the pinned `moq` revision in `bench/build/corpus.toml` (which invalidates historical A/B comparisons), cloning the private `moq-dev/moq.pro` repository from public CI runners, or rewriting `bench/build/*.sh` into Rust/`xtask` (owned by [bench-consolidate](/quest/m3/bench-consolidate.md)).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Add opt-in `rind` (public pinned rev) and `moq.pro` (local checkout) corpora to `bench/build/vango.sh` now alongside the pinned `moq` baseline rather than waiting for `m3/bench-consolidate` (rejected: deferring new corpora to `m3/bench-consolidate`; keeping only `moq` and `rust2`).

Implementation:
- **Public `rind` corpus (`bench/build/vango.sh`):**
  - Add a `rind` corpus entry pinning a commit of `https://github.com/kixel-ai/rind` and building/testing it with `--profile test-fast` (using [custom-profiles](/quest/m1/vango/custom-profiles.md)), measuring cold, warm, peer-hub, clippy, and test parity through the fixed parity checker ([vango-bench-parity](/quest/m0/vango-bench-parity.md)).
- **Opt-in local `moq.pro` corpus (`bench/build/vango.sh`):**
  - Because `moq-dev/moq.pro` is private, accept an explicit local checkout path (e.g., `MOQ_PRO_DIR` or `--moq-pro <path>`, failing loudly if selected without a valid checkout) and never clone `moq.pro` in default runs or public CI workflows.
  - Measure `rs/api` (heavy SQLx runtime queries + `axum` + `serde` + `utoipa` build shape) across cold, warm, clippy, and `--no-run` / unit-test parity (skipping DB-requiring integration tests only where the cargo arm skips them identically).
- **Baseline recording:**
  - Record an initial `rind` and `moq.pro` `vango`-vs-`cargo` table in [bench/build/README.md](/bench/build/README.md) so `vango` optimizations (including [dependency-opt-defaults](/quest/m1/vango/dependency-opt-defaults.md)) evaluate all three fleet build shapes.

## Hosts

- linux - `bench/build/vango.sh` reads Linux perf counters in the `build-bench` Nix dev shell

## Required

- [Fix bench/build/vango.sh test parity checker](/quest/m0/vango-bench-parity.md) - ensures reported parity on new corpora is sound
- [Expose --profile in vango CLI](/quest/m1/vango/custom-profiles.md) - required to run `rind` under `--profile test-fast`

## Related

- [Consolidate benchmark runners into Rust and swole](/quest/m3/bench-consolidate.md) - later migrates these corpus definitions into Rust/`xtask`
- [Optimized third-party dependency defaults in vango](/quest/m1/vango/dependency-opt-defaults.md) - uses `moq`, `moq.pro`, and `rind` numbers to evaluate default opt levels
