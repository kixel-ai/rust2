# [M] Verify the safe moq storage build through rust2-ts

## Goal

Pin the safe moq build and verify its log through translation. Keep matching
Rust traces for frame storage so model translation can replay them.

## Plan

✅ [December 11 decision](/quest/m3/ts-model/README.md). Moq's native CI runs
the kio and moq-net suites with and without `fast` and compares identical traces.
Reject reimplementing private storage in the translator or simulating epochs
in JS. The fast build retains the proved lock-free log and raw segment.

Advance the [model fixture](/nightly/ts/fixtures/model/Cargo.toml) and lockfile to
the landed revision with [explicit IDs](https://github.com/moq-dev/moq/pull/10624)
and safe storage. Keep `default-features = false` on moq-net, the fixture's only direct moq dependency,
which forwards to kio. Check the resolved normal graph for both fixture targets,
including the kixel-net edge. Fail if either fast path or the log's epoch
dependency is selected. Prove the check catches a second edge enabling fast.
Keep the codec canary green.

Drive the public log API in translated code and Rust built for wasm32.
Match the safe implementation's heap charges,
including reserve, growth, partial eviction, skip beyond end, refill and overflow.
Retain a read across eviction
as in `a_read_outlasts_eviction`, then try a fresh read and writer lookup.
Check writer drop and exactly-once destruction. Close safe-Rust translation
gaps generically and verify unsafe operations are refused at their spans.

Record public group and frame cases against the same safe Rust pin for
[model translation](/quest/m3/ts-model/translate.md). Check admission and
eviction at their boundaries, published slices held over suffix writes,
growth and sealing, conflicting overlaps and errors. Replay these through
TypeScript there, once the clock, tasks and codec are available.

## Waiting

- moq-dev/moq: [Land the safe feature-off build and native comparison](https://github.com/moq-dev/moq/issues/11389). Verify the landed manifests forward `moq-net/fast` to `kio/fast` without defaults re-enabling it, and both native suites and the fast-vs-safe differential pass on that revision.
