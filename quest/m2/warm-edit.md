# [M] Run a changed moq function sooner

## Goal

Measure from a warm moq-net body edit until moq-relay exercises the changed
behavior. Aim for 100× over warm Cargo for both sync and async edits under the
[performance plan](/quest/README.md#plan).

## Plan

Extend the [pinned build workload](/bench/build/README.md) with an observable
result for the called sync and async functions. Compare the same edit and
result on Cargo and [Blaze](https://github.com/indexable-inc/blaze), recording
the exact revisions and comparing Cargo on the candidate's Rust version where
possible. The old ra-jit benchmark handed every async edit back to Cargo.
Count unsupported edits and wrong results explicitly and report each edit's
wall time, with cold setup and deferred CPU work visible separately.

Use the critical path to decide whether to adopt a tool or prototype finer
invalidation. Record evidence for a maintained fork in [its ledger](/quest/m4/fork.md).
The [relink quest](/quest/m3/relink.md) owns testing the upstream flags when they land.
