# [S] Fix the intermittent extra action on rustdoc JSON restore

## Goal

In `vango-shim`'s `rustdoc_json_restores_in_another_worktree`, the second JSON worktree restores all seven actions and produces the same docs as uncached rustdoc.

## Plan

[Pipeline CI](https://github.com/kixel-ai/rust2/pull/1728) passed this test, then failed it after a benchmark documentation merge with no Vango changes. The first JSON worktree passed its assertions. After the second, the daemon reported eight actions and ten local hits instead of seven and eleven. [The earlier fix](https://github.com/kixel-ai/rust2/pull/1706) removed the outer build's loader path, but the second worktree's assertion omits the replay and background logs.

- Capture both logs on that assertion and compare each action's key and observed inputs across worktrees to identify the unexpected miss.
- Reproduce the differing input deterministically, fix its cause and keep the exact action, hit and JSON comparisons.
