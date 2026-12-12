# [S] vangod flush waits for vango-shim commits still on their way

## Goal

A `vangod` flush returns only after every commit a `vango-shim` already detached from Cargo has landed, so a build that follows a flush, or a runner that flushes before it ends, sees each result. Since [PR #1650](https://github.com/kixel-ai/rust2/pull/1650), the shim's forked child reports success to Cargo and then commits, and a flush that reaches the daemon before that child connects returns without it. `vango-shim`'s `rustdoc_json_restores_in_another_worktree` failed this way under `just ci` load (`actions` 6, expected 4: the HTML run's dependency compiles missed in the next run), and passes alone.

## Plan

- Make the child register its pending commit with the daemon before it writes the detach byte, and have flush wait for every registered commit to finish or its connection to drop, rather than adding waits or retries to the tests.
- Prove it by delaying the child between detach and commit (an injected sleep in a test build), so the test fails on the old ordering every run without loading the host.

Found in [PR #1668](https://github.com/kixel-ai/rust2/pull/1668).
