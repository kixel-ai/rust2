# [S] Check the encoder fixture's snapshot in the merge gate

## Goal

A change to rust2-ts's generated code that moves `nightly/ts/fixtures/encoder/expected/` fails `just ci`, as it does for every other fixture, rather than the nightly `Packages` job days later. Non-goal: running Chromium in the gate.

## Plan

Found by the 2026-12-11 nightly triage: [#1361](https://github.com/kixel-ai/rust2/pull/1361) changed the generated code and regenerated every snapshot the gate checks, but `encoder` is `#[ignore]`d for its Chromium run, so its snapshot went stale and `Packages` was red from 2026-12-08 through 2026-12-11.

- Split `encoder` in `nightly/ts/tests/fixtures.rs`. Its translation, `snapshot`, and `typecheck` become a test the gate runs: they need only the rust2-ts build of the fixture's workspace, not Chromium, `wasm-bindgen`, or the native build.
- The Chromium differential stays `#[ignore]`d for the nightly and replays the translation step rather than repeating it.
- See the new test fail on a stale snapshot, and record what it adds to a warm and a cold `just ts test` in the PR.
