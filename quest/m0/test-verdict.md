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

- **What reruns with unchanged inputs.** The longest tests now start first (nextest
  `priority`): the loom models, 10 to 22 s each, had started last, behind every fixture
  test, and ended the run. In nextest, a no-op `just ffi test` took 50 to 52 s, 36 to 44 s
  with the order; a `python.rs` edit 48 to 52 s, 38 to 40 s with it (after a 26 to 33 s
  rebuild); and a no-op at 4 threads, as `just gate` runs, 212 and 262 s, 111 and 115 s
  with it. Traced with `strace -f` on desktop, the programs the tests start spend
  about 250 s of wall between them on a no-op run: 140 s in 97 rust2-ffi exports, about 80 s
  in program runs (kotlin 18, python 15, protocol 10, node 9, dotnet 8, deno, dart, bun),
  and 22 s in 40 glue `cargo build`s. A `python.rs` edit adds a 25 s rebuild and the same
  mix (exports 145 s). Exports and program runs sit outside `step::Step`, so nothing replays
  them. Key them on content as `Step` keys builds:
  - Exports: `Step` keys a program by path and `--version`, so an export's key must also
    hold rust2-ffi's bytes, digested once per run (`step::once`), and the fixture's sources,
    lock, and path dependencies. A backend edit then changes every export's key, so exports
    replay only on no-op and test-only edits; a backend edit gains nothing from them.
  - Program runs: a backend edit leaves other languages' bindings and libraries unchanged,
    so their runs would replay. `node_dir` already stages everything Node loads in one
    directory, which makes `reads` that directory; build the others the same way, and check
    each `reads` list against one `strace -e trace=openat` of the run. A replay is sound only
    for a deterministic run. Before keying the loom binaries (`hold`, `thread`, `borrow`,
    `future`) on their own bytes, check that a backend edit leaves those bytes unchanged.
  - `tsc` and `kotlinc` (10 s in 3 runs) run unkeyed each time too.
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
  the run. nextest waits there too: 106 to 485 s at low priority, untimed by nextest. Each
  nextest run under mbx's test runner holds an `mbx reserve` of the whole pool (18 CPUs,
  24 GiB) for its whole run, and a compile enqueued after it waits until the run ends.
  Measured by exporting the facade 15 s into a `just ffi test`: the test run's reservation
  was enqueued at 0.3 s and admitted at 200 s, its tests ran 39 s, and the export's `moq`
  compile, enqueued at 16 s, was admitted at 242 s, as the run released the pool. So in
  `just ci` the export lane queues behind rust2's own test lane (its `moq-ffi` check took
  1m41s and finished just after the test lane's summary), and every agent's compile on the
  host queues behind any agent's test run. Its fix is mbx's, decided under `## Waiting`.
- **The queue.** The merge queue runner on `nixos` has not run the lanes yet. Compare its
  `ffi` step's time before and after from the merge groups' logs.
- **A driver edit.** It selects driver, ffi and ts. A full `just ci` on a shared input
  with every module's lanes at once (since made serial) took 497 s with ts cold.
  Replay a warm driver edit.

Compare verdicts with the full affected suite on passing and deliberately failing edits,
including a shared input that affects several backends. Report any work shifted to the
queue or nightly and its cost.

## Waiting

- Maintainer: Under mbx, each nextest run holds the whole scheduler pool (18 CPUs, 24 GiB) for its whole run, so a compile enqueued meanwhile waits until the run ends: in `just ci` the ffi export lane's facade check waits out rust2's own test lane (1m41s), and on the shared host every agent's compile waits out any agent's test run. The Plan asked rust2 to fix the facade check's cause, but the cause is in mbx's configuration (dotfiles' `mbx/config.toml`, `scheduler.tests = true`) and in mbx itself. How should it be fixed?
  - Ask mbx upstream to admit a test run's tests one at a time without holding the whole pool, tracked by a dotfiles quest (Recommended) - keeps the reason dotfiles turned `scheduler.tests` on (agents' parallel test runs oversubscribing the cores) and ends the stall for every repository, though only once upstream ships it
  - Turn off `scheduler.tests` in dotfiles now - ends the stall today, but agents' test runs oversubscribe the cores again, bounded only by `quest gate`'s load check when each starts
  - rust2 turns mbx's test scheduling off for its own nextest runs - unblocks rust2's lanes alone, while its tests skip the pool every other agent respects
  - Leave it - `just ci`'s lanes stay serialized under mbx, and the facade item stays open
