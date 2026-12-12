# [XS] vango-shim's rustdoc JSON restore test fails under the full suite

## Goal

`vango-shim::shim rustdoc_json_restores_in_another_worktree` passes every time under `just vango test` and `just ci`, not only alone. On Linux at main 26b4b116d it failed three times in a row in the full suite (in `just ci` and `just vango test`) and passed when run alone. The JSON run's stats counted one more stored action than the test expects: `(stats.actions, stats.local_hits)` was `(6, 2)` where `(compiles + 3, compiles)` is `(5, 2)` (vango/crates/vango-shim/tests/shim.rs, after the first `doc(&a, true)`).

## Plan

- Find which action is extra by recording the stored action keys when the counts differ. Suspects: the HTML pass storing an action it should pass through, and results that [#1650](https://github.com/kixel-ai/rust2/pull/1650) commits off Cargo's critical path landing after `fixture.stats()` reads them.
- Fix the cause. If the count depends on when commits land, have the test wait for the shim's pending commits to finish, as an event, not with a sleep. Don't loosen the assertion.
- Check with `taskset -c 0 just vango test` repeated a few times. Don't run parallel copies.

Found in [PR #1654](https://github.com/kixel-ai/rust2/pull/1654).
