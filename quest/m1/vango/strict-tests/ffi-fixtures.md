# [L] Build the ffi fixtures before their tests run

## Goal

Each default case in `ffi/tests/fixtures.rs` passes under strict `vango test` on Linux and macOS within the default 60 s limit, by running and checking what an earlier step built. Two groups may still fail until their own quests land: cases that run a JVM, which Vango stops until it [lets programs it didn't build wait](/quest/m1/vango/strict-tests/unfit-tests.md), and cases that run Bun or `swiftc`, which [crash in the sandbox](/quest/m1/vango/strict-tests/vango-sandbox.md).

## Plan

Follow the [epic's rules](/quest/m1/vango/strict-tests/README.md).

Today each case builds what it needs: `step/src/` runs nested Cargo for the `rust2-ffi` and `rust2-extract` exporters, the exports and the language compiles, writes them to the checkout's `.work/stage/fixtures`, and records stamps under `target`. The sandbox makes the checkout read-only, gives each run an empty target scratch directory and has no registry, so every case fails or starts cold. Even without the sandbox, 36 Linux cases and four macOS cases passed 60 s in [#2143](https://github.com/kixel-ai/rust2/pull/2143), including the `api_*` language drivers, `shapes::gate::*`, `two_exports_share_*`, `lock`, `target` and `remapped_spans`. Most of that time is cold or shared builds, not the check.

- Move the exporter builds, exports and language compiles into a stage step that the test recipe runs first. `Step::compile` can already run a compile as a cached `vango exec` action, and `xtask/src/ts.rs` already prebuilds for its tests through `RUST2_TS_PREBUILT`.
- Run the stage steps in parallel and skip fresh ones, so an edit rebuilds only what it reaches.
- The tests read the staged output, which the sandbox allows and records as an input of the verdict. A missing or stale stage fails with the command that builds it, never a silent rebuild or a skip.
- Some cases test the export itself, such as `lock`, `cached`, `target` and `remapped_spans`. Run the prebuilt exporter against a small crate with no registry dependency, writing to scratch. `lock` starts a dozen exports at once, so give it the smallest crate that still contends, and await the lock's release.
- Fix `cached` and `remapped_spans`, which fail under Vango even without the sandbox.
- Measure each case's time before and after. 60 s is firm: if one can't fit, stop and ask the maintainer.
