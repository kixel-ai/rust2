# [S] Add --profile monomorphization bloat report to rust2-lite

## Goal

Extend `rust2-lite` (`nightly/driver/lite/`) with a `--profile` mode that collects post-monomorphization MIR/codegen-unit statistics across selected workspace crates and emits a compact, agent-first ranked report of the top generic functions, `async` state machines, crates, and call sites multiplying compile CPU and LLVM IR size, guiding targeted compile-CPU cuts in `moq`, `moq.pro`, and `rust2`.

Non-goals: adding new deny-level lints automatically without evidence, duplicating `rust-pure`'s purity/no-panic checks, or replacing `rustc`'s `-Z self-profile` for raw compiler-pass timing.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ add `rust2-lite --profile` to surface monomorphization bloat directly from `rustc`'s mono-collector items in an agent-first ranked table + optional `--json`.

Implementation:
- Hook `collect_and_partition_mono_items` (or inspect `tcx.collect_and_partition_mono_items(())` after analysis) inside `nightly/driver/lite/` when `--profile` is passed (`just driver lite --profile -- -p <pkg>`).
- Aggregate per-generic-`DefId` and per-crate counts of:
  - total monomorphized instances (`Instance`),
  - total MIR basic blocks / statements across all instantiations (proxy for LLVM IR / optimization CPU cost),
  - async coroutine state-machine size/count, and
  - top instantiating crates / call-site spans.
- Emit a compact ranked text summary by default (top N hotspots with `file:line:col` spans and actionable `rust_lite` hints where an existing lint applies) plus `--json` for scripts and `bench/build` tracking.
- Test on fixtures with intentional generic/async monomorphization fan-out and run once on `moq` and `rust2` to verify actionable hotspot ranking.
