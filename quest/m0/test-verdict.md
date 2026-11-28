# [L] Shorten the wait from a rust2 edit to its test verdict

## Goal

After a representative edit, a developer gets the affected checks' verdict sooner.
Aim for 100× on warm edits under the [performance plan](/quest/README.md#plan).
Finish at 100× or when the worthwhile improvement has shipped and timings
show which checks account for the remaining wait.

## Plan

Replay real edits to a language backend, the shared driver, and an FFI fixture
through `just ci`. Record elapsed time through the verdict and CPU time by check;
measure the queue candidate separately. The dispatcher already selects modules.
In the [old queue measurements](/bench/ffi/README.md) a cache fix saved about 40 s
on export while nextest still took 535 to 860 s. Profile the current runner.

Trace the slowest selected module to the builds, fixture exports and test runs
that an edit invalidates. Try reusing identical artifacts or results where their
inputs can be tracked. Compare verdicts with the full affected suite on passing
and deliberately failing edits, including a shared input that affects several
backends. Report any work shifted to the queue or nightly and its cost.
