# [S] Fix the rustdoc_json_restores_in_another_worktree flake

## Goal

`vango-shim`'s `rustdoc_json_restores_in_another_worktree` test passes on every run, under `just ci`'s concurrent lanes as alone, by fixing its root cause rather than loosening its assertion.

## Plan

Found by [kixel-ai/rust2#1673](https://github.com/kixel-ai/rust2/pull/1673), which changes nothing under `vango/`: on 2026-12-12 the test failed twice in a row at `vango/crates/vango-shim/tests/shim.rs:601`, once inside `just ci` and once alone right after it, with `left: (6, 2)` and `right: (5, 2)` for `(stats.actions, stats.local_hits)`, so the JSON `cargo doc` stored four actions where the test expects three. It then passed four times alone, on `origin/main` and on the branch.

- Reproduce by slowing only the code under test (such as pinning the shim's daemon thread or the doc build to one core with `taskset`, or a delay injected before the daemon counts an action), never by loading the host.
- Find which fourth action the JSON run stores: the HTML run's `compiles` baseline is taken from `fixture.stats().actions` right after `doc(&html, false)`, so an action the HTML run commits late, off Cargo's critical path since [kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650), would land in the JSON run's count. If so, wait for the daemon to commit the HTML run's actions before reading the baseline.
