# [XS] vango-shim's rustdoc JSON restore test flakes on daemon stats

## Goal

`vango-shim`'s `rustdoc_json_restores_in_another_worktree` passes on every run, in a full `just vango test` as well as on its own. On [PR #1662](https://github.com/kixel-ai/rust2/pull/1662)'s merge with main (no `vango-shim` change), it failed once in a full run at `vango/crates/vango-shim/tests/shim.rs:601`, the `(stats.actions, stats.local_hits)` check after the first JSON workspace. It passed when rerun alone. On [PR #1673](https://github.com/kixel-ai/rust2/pull/1673) (no `vango/` change) it failed twice in a row on 2026-12-12, once inside `just ci` and once alone right after, with `left: (6, 2)` and `right: (5, 2)`: the JSON `cargo doc` stored four actions where the test expects three. It then passed four times alone, on `origin/main` and on that branch.

## Plan

- Reproduce it by slowing only the test, such as pinning it to one core with `taskset` or delaying the daemon's store path, never by loading the host.
- Trace which commit or restore produced the unexpected count. The fixture already flushes before reading stats (`shim.rs:164`), and the daemon records local hits before it acknowledges a restore, so a missing wait for the JSON run is not the cause. Check instead whether the extra action is one the HTML run commits late, off Cargo's critical path since [PR #1650](https://github.com/kixel-ai/rust2/pull/1650), after the flush the HTML run's `compiles` baseline (`fixture.stats().actions` after `doc(&html, false)`) reads.
- Fix that root cause rather than retrying or loosening the counts.
