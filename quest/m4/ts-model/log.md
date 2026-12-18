# [M] Verify the safe moq storage build through rust2-ts

## Goal

Pin the safe moq build and verify its log through translation. Keep matching
Rust traces for frame storage so model translation can replay them.

## Plan

✅ [December 11 decision](/quest/m4/ts-model/README.md). Moq's native CI runs
the kio and moq-net suites with and without `unsafe` and compares their traces.
Reject reimplementing private storage in the translator or simulating epochs
in JS. The `unsafe` build retains the proved lock-free log and raw segment.

Decided 2026-12-18 (advisor, /quest-run): pin a revision verified by the post-merge
nightly. [Moq's storage change](https://github.com/moq-dev/moq/pull/11928)
[landed](https://github.com/moq-dev/moq/commit/f2ace8425e70148e0f542cc215e88b119954df21)
with `moq-net/unsafe` forwarding to `kio/unsafe` and `kixel-net/unsafe`.

Advance the [model fixture](/nightly/ts/fixtures/model/Cargo.toml) and lockfile to
the nightly-verified revision with [explicit IDs](https://github.com/moq-dev/moq/pull/10624)
and safe storage. Keep `default-features = false` on moq-net, the fixture's only direct moq dependency,
which forwards to kio. Check the resolved normal graph for both fixture targets,
including the kixel-net edge. Fail if any of these crates enables `unsafe` or the log's epoch
dependency is selected. Prove the check catches a second edge enabling `unsafe`.
Keep the codec canary green.

Drive the public log API in translated code and Rust built for wasm32.
Match the safe implementation's heap charges,
including reserve, growth, partial eviction, skip beyond end, refill and overflow.
Retain a read across eviction
as in `a_read_outlasts_eviction`, then try a fresh read and writer lookup.
Check writer drop and exactly-once destruction. Close safe-Rust translation
gaps generically and verify unsafe operations are refused at their spans.

Record public group and frame cases against the same safe Rust pin for
[model translation](/quest/m4/ts-model/translate.md). Check admission and
eviction at their boundaries, published slices held over suffix writes,
growth and sealing, conflicting overlaps and errors. Replay these through
TypeScript there, once the clock, tasks and codec are available.

## Waiting

- moq-dev/moq: Find a revision whose post-merge nightly passes both native storage suites and the safe-vs-`unsafe` log and model trace comparisons in [net-features.sh](https://github.com/moq-dev/moq/blob/main/sh/rs/net-features.sh). The [first post-merge nightly](https://github.com/moq-dev/moq/actions/runs/49861876376) failed compiling moq-net's safe async integration tests.
