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
- **mbx's machine-wide scheduler.** It is the largest term in a developer's wait on the
  shared host, and it, not computation, made the stand-in facade's check slow. Twelve
  exports of `.work/moq-ffi` (the export alone, each run gated) took 8.4 to 249 s wall on
  8.3 to 11 CPU s:

  | wall s | 8.4 | 9.5 | 9.9 | 20 | 23 | 24 | 37 | 45 | 58 | 94 | 105 | 249 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|
  | CPU s | 8.3 | 8.9 | 9.3 | 10.1 | 10.0 | 9.3 | 9.0 | 9.1 | 10.2 | 9.1 | 10.0 | 11.0 |

  Through each slow run the process tree sampled every 2 s held mbx's `mbx-rustc` shim in
  `hrtimer_nanosleep` with no rustc beneath it. In the scheduler log the facade's compile is
  named `moq`, its lib name, which is why no `moq_ffi` entry turned up before. On two slow
  runs it went from `enqueued` to `admitted` in 48 and 96 s at `low` priority, charged 1 CPU
  and 2 GiB. The log rotates at 8 MB, about a minute on this host, so it must be read during
  the run. nextest waits there too: 106 to 485 s at low priority, untimed by nextest. Neither
  wait is rust2's work: the scheduler shares the host's capacity among every agent's builds.
  Each compile rust2 avoids also avoids a turn in that queue.
- **The queue.** The merge queue runner on `nixos` has not run the lanes yet. Compare its
  `ffi` step's time before and after from the merge groups' logs.
- **A driver edit.** It selects driver, ffi and ts. A full `just ci` on a shared input
  with every module's lanes at once (since made serial) took 497 s with ts cold.
  Replay a warm driver edit.

Compare verdicts with the full affected suite on passing and deliberately failing edits,
including a shared input that affects several backends. Report any work shifted to the
queue or nightly and its cost.
