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
`cargo run`.

`step::Step` replays by content each export of a fixture (keyed on the exporter's bytes,
the fixtures' workspace, cargo's config, and any `go.mod` above its output), the api
fixture's Python, Node, and Kotlin runs, every protocol check (a pass replays while its
driver and scripts are unchanged), and the web and Node `tsc` checks.
Decided 2026-12-01 (maintainer, /quest-run): ✅ replay the runs whose outcome depends on
thread scheduling (the bindings' `threads` cases and the protocol scripts) on dev edits and
in the merge queue, but have the nightly always rerun them fresh (rejected: replay
everywhere including the nightly; never replay them). The nightly sets `RUST2_FRESH`, under
which `Step::scheduled` drops the stamps of every protocol check and every run of a binding's
cases (many race threads besides `threads`), so each day samples scheduling afresh.
`tests/loom/verdict.rs` replays each loom model's pass while its test binary's bytes are
unchanged, which a backend edit leaves them. `lock`'s checks run at once, each export in a
target directory of its own under the scratch directory's `builds/`. `api_surface` checks
`surface/api` against the tests' export, so `just ffi surface --check` exports the api
fixture no more. Measured on a 15-core Mac
shared with other agents, `just ffi test`:

| edit | test phase, before | after | CPU s, before | after |
|---|---|---|---|---|
| none | 128 s | 114 s | 527 | 367 |
| `python.rs` | 187 s | 172 s | 1006, with the rebuild | 816, with the rebuild |

The test phase is nextest's own time; before it each run waited 1 to 8 minutes on mbx's
scheduler, which it does not time. In a full run, a replayed test still took 10 to 15 s,
its wait for the run's reserved capacity: `lacks`, which replays in 0.07 s alone, took 15 s.
The loom binaries alone went from 181 CPU s to 2.2, and `lock` from 126 to 180 s to 82 s
(5 s replayed). A `python.rs` edit that breaks the Python backend failed the six Python
tests and passed the rest, as the full suite did; its revert reran and passed them.

A step also keeps an expected failure that aborts (`SIGABRT`), as a binding's broken
contracts do, so those cases replay too; until then each rerun every time, `api_node`'s 15
of them about 25 s, much of it the host's crash handler. The shapes crate is written only
when what it keeps changes: the census reads every item from a crate of its own,
`<name>-census`, where its source was written twice each run before, so cargo rebuilt both
glue libraries every run. The shapes census and export, `runtime_names`'s export, and each of
`leaf_profile`'s exports (each set of cargo args into a directory of its own) replay over
`package_reads`, the package's manifest, lockfile, sources, and cargo's config; each copies
its Python beside the extension apart from the export, which its stamp digests. Each of the
corpus's language checks replays over its own language's part of the export, and the XZ
packing of the library `api_kotlin` loads replays while the library is unchanged. An
`strace -e trace=openat` of each of these runs opened nothing in its package besides what
its `reads` list. Measured on a 24-core Linux host shared with other agents, `just ffi test`'s
test phase:

| edit | before | after |
|---|---|---|
| none | 34 s | 11 to 14 s |
| `python.rs`, changing the generated Python | 30 and 35 s | 24 s |

The `python.rs` edit's run took 208 CPU s before and 166 after, its exporter build restored
from the cache in both. A C# backend that emits invalid C# failed the four C# tests, the
shapes' and `runtime_names`'s among them, and passed the other 222, as the full suite did;
its revert passed all. After an edit the api fixture's export and glue, about 10 s, lead
every test that loads it, and then each binding's own runs. What remains:

- **What still reruns with unchanged inputs.** With no edit, the slowest tests now take 7
  to 9 s each under a full run's load: `reexport`, `api_web`, `go_module`,
  `go_reserved_packages`, `export_is_relocatable`, `target`, `remapped_spans`.
  - The exports of the other scratch packages (`package()`: `reexport`,
    `go_reserved_packages`, `target`, `remapped_spans`, `standard_names`, the census
    tests), through `package_exported`. `reexport`, `go_reserved_packages`, and `lacks`
    also export one after another, as `lock` did.
  - The runs of the api fixture's C, C++, Swift, Go, Dart, and C# programs outside protocol
    checks, and the shapes' drivers' runs.
  - In one full run after a `python.rs` edit, `api_kotlin` reran its runs, though its
    classes and glue were unchanged; its keys then held. Find which read moved.
  - The glue `cargo build`s, which cargo finds fresh, but each through mbx's shim.
  - Check each `reads` list against an `strace -e trace=openat` of its run before keying
    it, as this round did for its own.
- **Each export's fixed cost.** Through mbx's cargo shim an unchanged export of the small
  `lock` fixture took about 8 s wall and 5 CPU s, most of it in four cargo invocations of
  about 2 s each rather than in analysis. Every export a backend edit reruns pays it.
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
  24 GiB) for its whole run, and a compile enqueued after it waits until the run ends, in
  the one run measured, exporting the facade 15 s into a `just ffi test`: the test run's reservation
  was enqueued at 0.3 s and admitted at 200 s, its tests ran 39 s, and the export's `moq`
  compile, enqueued at 16 s, was admitted at 242 s, as the run released the pool. So in
  `just ci` the export lane queues behind rust2's own test lane (its `moq-ffi` check took
  1m41s and finished just after the test lane's summary), and every agent's compile on the
  host queues behind any agent's test run. Its fix is mbx's, decided in [mbx's test pool](/quest/m0/mbx-test-pool.md).
- **The queue.** The merge queue runner on `nixos` has not run the lanes yet. Compare its
  `ffi` step's time before and after from the merge groups' logs.
- **A driver edit.** It selects driver, ffi and ts. A full `just ci` on a shared input
  with every module's lanes at once (since made serial) took 497 s with ts cold.
  Replay a warm driver edit.

Compare verdicts with the full affected suite on passing and deliberately failing edits,
including a shared input that affects several backends. Report any work shifted to the
queue or nightly and its cost.

## Related

- [mbx's test pool](/quest/m0/mbx-test-pool.md) - the fix for the scheduler wait above, decided apart so this quest's replay work goes on
