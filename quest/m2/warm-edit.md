# [S] Run a changed moq function sooner

## Goal

Measure from a warm moq-net body edit until moq-relay exercises the changed
behavior. Aim for 100× over warm Cargo for both sync and async edits under the
[performance plan](/quest/README.md#plan).
Finish at 100× or after shipping the worthwhile gain and recording what
still sets the edit-to-run time for each kind of edit.

## Plan

The [build benchmark](/bench/build/README.md#edit-to-run) times each body edit until
moq-relay runs it and counts wrong results. Measured on 2026-11-29: warm Cargo takes
5.2 s for the sync edit and 6.0 s for the async one, 31 ms of it moq-relay reaching the
edit, so 100× leaves about 25 ms to compile it. Compiling and linking set the rest: an
early cutoff of the dependents saves at most 2.4× ([fork ledger](/quest/m4/fork.md)),
so only compiling the changed functions alone, as ra-jit and Blaze do, can get there.
Neither does on moq today: ra-jit hands every async edit to cargo and links a relay that
never runs the sync edit, and Blaze builds no moq-relay at all.

Decided 2026-11-29 by the `/quest-run` coordinator while the maintainer was away, open to
the maintainer at review: wait on Blaze, the one candidate that compiles only the changed
functions, with no daemon (rejected: prototyping function-level patching on stock rustc in
rust2, an XL compiler project; closing the quest at the measured baseline).

What remains, once a Blaze release builds moq-relay on x86-64 Linux: add it as a benchmark
variant against Cargo on Blaze's own rustc, with the sync and async body edits and their
exercise, and record the result beside the measurements above. Record evidence for a
maintained fork in [its ledger](/quest/m4/fork.md).
The [relink quest](/quest/m3/relink.md) owns testing the upstream flags when they land.

## Waiting

- Maintainer: file Blaze's moq-relay blockers (the lockfile with moq-auth's published self, usage-derive's Wasm proc macro, moq-congestion's imports, kio's borrow errors, out-of-package examples) and ra-jit's hanging sync edit at indexable-inc/blaze? Blaze takes AI-assisted contributions.
  - File them (Recommended) - each blocks every moq edit, and moq is a reproducer they can run
  - Do not file - wait for Blaze to find them
- indexable-inc/blaze: a release builds moq-relay on x86-64 Linux, the benchmark runner's platform, at the benchmark's moq pin. Check that the newest [release](https://github.com/indexable-inc/blaze/releases) ships an `x86_64-unknown-linux-gnu` archive, then run its `blaze build -p moq-relay` in the pinned moq checkout and see it exit 0.
