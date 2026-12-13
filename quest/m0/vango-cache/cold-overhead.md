# [M] Cut vango-shim's remaining cold-build overhead

## Goal

On a quiet Linux host, a cold `vango-shim` build takes at most 1.05× uncached Cargo's wall time
(median of alternating paired ratios in [the shim benchmark](/bench/build/vango-shim.sh)).
Bound the overhead in total CPU time and retired instructions across the whole build, including detached work.

## Plan

Decided 2026-12-13 (maintainer, /quest-run): Attribute the critical path before optimizing.
First extend `bench/build/vango-shim.sh --pairs` to measure Cargo, detached shims and compilers,
uploaders and the private `vangod` through `flush` (e.g. with cgroup CPU and perf counters).
Report Cargo wall time and drain separately, plus paired medians and ranges for wall time,
total CPU and retired instructions relative to uncached Cargo. Clear target and store each leg.
Measure steady-state cold builds with warm `XDG_CACHE_HOME` tool memos separately from first-ever
toolchain startup with empty memos.

Decided 2026-12-13 (maintainer, /quest-run): Use the 1.05× quiet-host budget. Reject ≤1.00×
on a loaded host, where [the drain-time fix](https://github.com/kixel-ai/rust2/pull/1704)
cut median flush from 102.5 to 2.1 ms but seven paired wall ratios still spanned 0.6568–2.0337×
(median 1.1720×). Use retired instructions as the signal under shared load.

Decided 2026-12-13 (maintainer, /quest-run): Trace the last dependency chain through `vango-cache`
and `vango` against Cargo timings. Distinguish blocking time from overlapping CPU and I/O contention.
Check for work that can be removed before tuning seccomp wakeups.

- Incremental workspace builds enter namespaces twice (`Mounts::probe` and `spawn`). Separate
  setup, `input_sets_local` round trips, seed snapshots and synchronous upload acceptance from
  background streaming.
- Roughly 300 C compiles and build scripts await `native::store`. Measure competition for
  `vangod`'s eight store slots even when those actions finish early.
- Separate scheduler delay from serialized seccomp notification work, including `poll` before
  each receive, `process_vm_readv` contention on `mmap_lock`, relative-path reads of
  `/proc/<pid>/cwd`, ID validation and paths discarded only after exit.
- Measure both `target/debug/deps` scans per compile and concurrent cold `toolchain()` probes
  that bypass `Memo::get`'s lock and truncate the memo in place.

Simplify the work that explains the gap, then repeat the same paired measurements.
