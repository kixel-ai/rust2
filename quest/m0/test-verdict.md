# [L] Shorten the wait from a rust2 edit to its test verdict

## Goal

After a representative edit, a developer gets the affected checks' verdict sooner.
Aim for 100× on warm edits under the [performance plan](/quest/README.md#plan).
Finish at 100× or when the worthwhile improvement has shipped and timings
show which checks account for the remaining wait.

## Plan

`just ci`'s test phase runs ffi's export checks beside its nextest run as concurrent
lanes. Modules still run one after another, since one module's lanes already fill the
4-core runner `just gate` uses. On Linux and macOS the ffi recipes run the exporter
outside cargo's build lock, which `cargo run` held for a whole export; Windows keeps
`cargo run`. Measured on desktop (24 cores,
shared with other agent sessions, load 6 to 23), a warm edit to one backend
(`ffi/src/python.rs`) costs about 530 to 590 CPU seconds through `just ci --only=lint,quest,ffi`.
Wall time is mostly queueing: the same edit took 430 and 887 s serially, and 230 and
813 s in lanes. What remains:

- **The stand-in facade's check.** `moq-write`'s export of `.work/moq-ffi` took 6.4 to
  10.8 s in 6 of 15 runs and 40 s to 7 minutes in the other 9. The slow runs include
  standalone and serial ones, and a fixture-only edit that left both rust2-ffi and moq
  unchanged. A fast run is compute-bound (9.5 s wall, 9.1 CPU s). Its rustc runs under the
  rust2-ffi wrapper, and no entry in mbx's scheduler log names it. It now bounds the export
  lane. Record CPU time beside wall time on a slow run, and sample its rustc with `perf`,
  to tell computation from a wait, then fix the cause.
- **What reruns with unchanged inputs.** A no-op `just ffi test` still takes 64 s wall and
  about 210 CPU seconds. The longest tests are `lock` (38 s, about ten sequential exports),
  `api_node` (35 s: node, deno and bun, once per case), `api_kotlin`, and each `shapes::gate`
  (20 to 25 s each). Exports and program runs sit outside `step::Step`, so nothing replays
  them. Key them on content as `Step` keys builds, listing in `reads` every file a run loads.
  A replay is sound only for a deterministic run. Before keying the loom binaries (`hold`,
  `thread`, `borrow`, `future`) on their own bytes, check that a backend edit leaves those
  bytes unchanged.
- **The surface's second api export.** `just ffi surface` exports the api fixture with the
  same arguments as the tests' `api()`, into another directory. Checking `surface/api`
  against the tests' export would drop one api analysis per edit.
- **mbx's machine-wide scheduler.** nextest waited 106 to 485 s for "machine-wide scheduler
  capacity" at low priority, and nextest does not time that wait. It belongs to mbx and the
  shared host, not to rust2, but it is the largest term in a developer's wait there.
- **The queue.** The merge queue runner on `nixos` has not run the lanes yet. Compare its
  `ffi` step's time before and after from the merge groups' logs.
- **A driver edit.** It selects driver, ffi and ts. A full `just ci` on a shared input
  with every module's lanes at once (since made serial) took 497 s with ts cold.
  Replay a warm driver edit once the facade check is fixed.

Compare verdicts with the full affected suite on passing and deliberately failing edits,
including a shared input that affects several backends. Report any work shifted to the
queue or nightly and its cost.
