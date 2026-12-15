# [M] Eliminate surgical-overlay binary bloat in vango-driver

## Goal

Stop `nightly/driver/vango`'s dev-library export mode from bloating linked executables (currently growing `moq-relay` from `524 MB` to `977 MB` and making ELF splicing take `2.54 s` on top of a `53.4 ms` single-function compile), cutting spliced edit-to-marker latency toward sub-second wall time while preserving test-overlay and single-function splice soundness.

Non-goals: dropping the `vango-driver` overlay or modifying stock stable `rustc` builds.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit): ✅ prioritize fixing surgical-overlay binary bloat in `m2` ahead of [mir-vm async-shims](/quest/m2/mir-vm/async-shims.md), since single-function overlay compilation already runs in `53.4 ms` CPU with full real-Rust/FFI/multi-threaded semantics and the remaining `2.54 s` splice cost is dominated by the `524 -> 977 MB` binary inflation (rejected: leaving overlay bloat unaddressed while investing in a parallel custom async runtime in `mir-vm`).

- **Eliminate unconditional all-private export bloat (`nightly/driver/vango/src/library.rs`, `privacy.rs`):**
  - Measure what drives the `524 -> 977 MB` growth in `moq-relay` when `library.rs:78-83` overrides `reachable_set` to export every local `DefId` (extra codegen, unstripped debuginfo, exported symbols, or kept dead functions across lld `--gc-sections`).
  - Keep linked non-test binaries (like `moq-relay`) slim — e.g., only exporting private symbols actually reachable from tests/splice targets, allowing linker GC of unreferenced private exports in binaries, or separating test-overlay export metadata from binary-linked codegen — and eliminate `privacy::mirror`'s $O(\text{depth} \times \text{num\_definitions})$ scan under a global `Mutex`.
- **Verify & benchmark:**
  - Verify `bench/build/vango-overlay-test.sh` and `nightly/driver/vango/tests/` pass with zero semantic regressions.
  - Run `bench/build/vango-overlay.sh` before and after and record linked `moq-relay` binary size, single-function compile CPU/wall time, splice wall time, and edit-to-marker total in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - `bench/build/vango-overlay.sh` and ELF splicing run on Linux

## Related

- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - pairs sub-second surgical splice with affected-only inner-loop test execution
- [Deterministic kio and tokio::sync async shims in mir-vm](/quest/m2/mir-vm/async-shims.md) - gated on these post-overlay measurements
