# [XS] vango-shim's rustdoc JSON restore test flakes on daemon stats

## Goal

`vango-shim`'s `rustdoc_json_restores_in_another_worktree` passes on every run, in a full `just vango test` as well as on its own. On [PR #1662](https://github.com/kixel-ai/rust2/pull/1662)'s merge with main (no `vango-shim` change), it failed once in a full run at `vango/crates/vango-shim/tests/shim.rs:601`, the `(stats.actions, stats.local_hits)` check after the first JSON workspace. It passed when rerun alone.

## Plan

- Reproduce it by slowing only the test, such as pinning it to one core with `taskset` or delaying the daemon's store path, never by loading the host.
- Trace which commit or restore produced the unexpected count. The fixture already flushes before reading stats (`shim.rs:164`), and the daemon records local hits before it acknowledges a restore, so a missing wait is not the cause.
- Fix that root cause rather than retrying or loosening the counts.
