# [M] Fuse clippy into dev and test builds in vango

## Goal

`vango` eliminates redundant `clippy` frontend recomputation over stock `rustc` by running `clippy-driver` inside dev `build` and `test` compilations (never `--release`, where `clippy-driver` forces `-Zmir-opt-level=0`), keying every action and incremental directory on its exact compilation identity (`profile`, `features`, `cfg`, `panic`, `--test`, `emit` kind, and `driver`) so identical units share artifacts across commands without corrupting check-only vs codegen metadata or mixing dev and dev-dep feature graphs.

Non-goals: modifying `rustc`'s incremental cache (`Options::dep_tracking_hash` for cross-command `check` → `build` or `dev` → `release` reuse, tracked in [the rustc fork ledger](/quest/m4/fork.md)), running nightly-only `rust2-driver` lints inside stable builds (runs as its own nightly check pass in [boundary-lint](/quest/m2/rust-lite/boundary-lint.md)), or skipping `mir_borrowck` (Tier-1 `yolo`, measured as a non-reason in `fork.md`).

## Plan

Decided 2026-12-09 (maintainer, `/quest-plan`): ✅ add fused `clippy` + `build`/`test` execution to `vango` over stock `rustc`, while recording `rustc`-only cross-command/cross-opt-level `dep_tracking_hash` reuse in [the rustc fork ledger](/quest/m4/fork.md) (rejected: leaving `vango` without fused tiers; starting a `rustc` fork spike now; dropping).

Grounded in the 2026-12-09 tiered-pipeline CPU spike on `moq` (`ee5ac74371`, `rustc 1.102.0-nightly`):

- On stock Cargo in one shared `--target-dir`, running sequential `check` → `clippy` → `build` → `test --no-run` on `moq-relay` burns **575.7 CPU-s** (`216.8s` + `19.6s` + `196.6s` + `142.6s`). Cargo assigns distinct `-C metadata` hashes per `(CompileMode, wrapper, profile, --test)`, and stock `rustc` discards its entire `query-cache.bin` whenever `--emit`, `-C opt-level`, `-W`, or `clippy-driver` changes.
- Standalone `clippy` on `moq-net` costs **11.51 CPU-s** (`async`) / **4.79 CPU-s** (`--no-default-features`), yet `clippy`'s own lint queries (`crate_lints`, `lint_mod`, `early_lint_checks`) are only **~10.3%** of instructions—~90% is redundant `parse`/`expand`/`resolve`/`typeck`/`mir_borrowck`.
- What `vango` fixes over stock `rustc`:
  - **Single-pass `clippy-driver` on dev/test builds**: drive workspace crates with the toolchain's own `clippy-driver` inside `vango build` (dev) and `vango test` so CI and agent loops never pay a separate `cargo clippy` pass. Never fuse `clippy-driver` into `--release` (it disables MIR optimizations).
  - **Strict action & incremental keys**: include `(profile, resolved features, cfg, panic strategy, --test, emit kind, driver identity, lint flags)` in both the content-addressed cache key and per-unit incremental directory. This lets `vango build` and `vango test` share any crate whose resolved unit is identical, keeps `--emit=metadata` check artifacts separate from `--emit=metadata,link` codegen artifacts (since `rustc`'s `should_encode_mir` only encodes generic/inline MIR under codegen), and avoids clobbering incremental query caches when switching between `vango check` and `vango test` (or across `moq`'s dev-dep features like `moq-net/fuzz` and `moq-clock/sim`).
  - **No throwaway `check` inside a build/test command**: within a `vango build` or `vango test` command, pipeline `.rmeta` directly from `--emit=metadata,link` rather than running a separate metadata-only lint/check pass first (as `moq`'s `lint-targets` does today in `moq-dev/moq#11163`). Sequential `vango check` followed later by `vango build` remains separate on stock `rustc` and is tracked in [the rustc fork ledger](/quest/m4/fork.md).

## Required

- [Build Cargo workspaces directly with vango over stock rustc](/quest/m2/vango/graph-and-cache.md) - provides the vango DAG scheduler and action cache keys

## Related

- [Single-binary test linking and early cutoff in vango](/quest/m2/vango/test-consolidation-and-cutoff.md) - consolidates test links and cuts off unchanged downstream crates
- [Waiting: a rustc fork](/quest/m4/fork.md) - tracks splitting `Options::dep_tracking_hash` in `rustc` for cross-command `check` -> `build` and `dev` -> `release` frontend reuse
