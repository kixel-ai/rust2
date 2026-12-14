# [S] Keep concurrent Vango fixture tests within nextest's time budget

## Goal

Run the full Vango suite on shared Linux builders without fixture tests going slow or timing out. Keep nextest's existing timeouts and assertions.

## Plan

- In [the remote input sets PR](https://github.com/kixel-ai/rust2/pull/1787), a Linux `just ci` run timed out 25 tests across the build, graph, metadata and splice binaries at 60 seconds. Another 20 passed after the 30-second slow warning. Even `fixture_matches_cargo`, which compares metadata without restoring cached actions, timed out.
- Measure where those tests spend time in `just vango test` versus isolated runs. Check for shared Cargo locks and nested build parallelism in the child processes launched by [the fixture](/vango/crates/vango/tests/fixture/mod.rs).
- Fix the measured bottleneck and compare the full suite's elapsed time and slowest tests before and after.
