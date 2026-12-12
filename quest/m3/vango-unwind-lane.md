# [M] Unwind lane for vango's panic=abort tests

## Goal

A workspace that opts in to vango's `panic = "abort"` test mode (`vango/README.md`) runs its whole suite there: test targets whose tests need unwinding build and run in an unwind lane, the rest share the abort graph with `vango build`, and the combined cost is measured against Cargo before vango claims a net win.

## Plan

- Found by [the profiles-and-abort PR](https://github.com/kixel-ai/rust2/pull/1657), which shipped the abort mode without a lane: on `moq`, 31 of 6361 tests fail under `-Z panic-abort-tests` ([bench/build/README.md](/bench/build/README.md#panic-abort-for-dev-and-tests)), 8 of them in `test-env`'s child re-run (`the child ran no test named main`), not in unwinding, and others check `tokio`'s `JoinError::is_panic` inside dependencies, so no local `#[should_panic]` count finds them.
- Define the lane at test-target granularity: an unwind target links a second, unwind copy of its dependency closure, so measure the combined retired instructions of the abort graph plus that closure on `moq` against [the `panic-abort` baseline](/bench/build/README.md#panic-abort-for-dev-and-tests).
- Proc macros' own tests already unwind, so `kio-macros` ([moq-dev/moq#11316](https://github.com/moq-dev/moq/issues/11316)) needs no lane.

## Waiting

- Maintainer: how does a test target join the unwind lane, given the configless rule and that rerunning hides abort-only failures?
  - Rerun on failure (Recommended) - a test binary that fails under abort reruns its failing tests under unwind, and vango reports each that passes only there by name, so the suite passes with no config while the report keeps the abort-only failures visible
  - Inline source attribute - a test target opts in with an attribute next to its code, which needs no rerun but is a source change each consumer makes
  - Fix the tests upstream - no lane; consumers make their tests abort-safe, which leaves `moq`'s 31 failures to fix by hand before it can opt in

## Hosts

- linux - [the build-speed benchmark](/bench/build/README.md) reads perf counters in a Linux Nix dev shell
