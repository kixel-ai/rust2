# [M] Profile and cut surgical-overlay splice latency, binary bloat, and async edit baseline

## Goal

Profile where the `2.54 s` splice wall time and `524 -> 977 MB` executable growth go in `vango`'s surgical-overlay edit loop (`nightly/driver/vango` + `vango/src/splice/`), optimize the measured dominant contributors to push edit-to-marker latency toward sub-second, and record an explicit `moq-net --features async` edit-to-verdict benchmark covering both eligible sync edits and non-spliceable `async fn` rebuilds so [mir-vm/async-shims](/quest/m2/mir-vm/async-shims.md) has real async comparison data.

Non-goals: dropping the `vango-driver` overlay, modifying stock stable `rustc` builds, or using `--affected` in merge-queue CI.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` Vango audit, refined after `/quest-review` and `/quest-advice`): ✅ measure and cut surgical-overlay splice latency and binary bloat ahead of [mir-vm/async-shims](/quest/m2/mir-vm/async-shims.md), and produce an explicit `moq-net --features async` edit-to-verdict benchmark (sync edits + real async rebuilds) to inform the `mir-vm` async decision gate (rejected: attributing the `2.54 s` splice cost to binary size without profiling; gating `async-shims` without an async workload measurement).

- **Profile splice phases & binary-size sensitivity first:**
  - In [bench/build/README.md:329-334](/bench/build/README.md#compiling-one-definition), both stock incremental (`524 MB`) and one-definition overlay (`977 MB`) measured `2.54 s` median splice time (which also includes recording the patched executable). Break down wall and CPU time across undo/restore, ELF patching, executable/input digesting, patch recording, and binary size before prescribing fixes.
- **Optimize the measured contributors (`nightly/driver/vango`, `vango/src/splice/`):**
  - Cut the dominant splice/digest/recording/undo bottlenecks identified by the profile.
  - Reduce unnecessary `524 -> 977 MB` linked-binary growth from exporting every local `DefId` in `library.rs:78-83` (e.g., limiting exported private symbols or allowing linker GC of unreferenced private exports in non-test binaries) and eliminate `privacy::mirror`'s $O(\text{depth} \times \text{num\_definitions})$ scan under a global `Mutex`.
- **Measure both sync and async workloads on `moq-net --features async`:**
  - Verify `bench/build/vango-overlay-test.sh` and `nightly/driver/vango/tests/` pass with zero semantic regressions.
  - Run `bench/build/vango-overlay.sh` before and after and add an explicit `moq-net --features async` edit-to-verdict benchmark covering BOTH eligible synchronous body edits (spliced) AND real `async fn` edits (which `splice/classify.rs:583` excludes from splicing and rebuilds natively), recording binary size, compile CPU/wall, splice/rebuild wall, and edit-to-verdict totals in [bench/build/README.md](/bench/build/README.md).

## Hosts

- linux - `bench/build/vango-overlay.sh` and ELF splicing run on Linux

## Related

- [Per-test affected selection in vango test](/quest/m1/vango/affected-tests.md) - pairs fast native surgical splice with local-only affected-test execution
- [Deterministic kio and tokio::sync async shims in mir-vm](/quest/m2/mir-vm/async-shims.md) - gated on the `moq-net --features async` sync and async measurements from this quest
