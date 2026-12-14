# [S] Identify the intermittent extra action on rustdoc JSON restore

## Goal

In `vango-shim`'s `rustdoc_json_restores_in_another_worktree`, the second JSON worktree restores all seven actions and produces the same docs as uncached rustdoc.

## Plan

[Pipeline CI](https://github.com/kixel-ai/rust2/pull/1728) reported eight actions and ten local hits instead of seven and eleven. [The replay regression](https://github.com/kixel-ai/rust2/pull/1805) reproduced those counts by moving the HTML checkout. The registry dependency's metadata had recorded a directory probe of the old checkout. The original test left that checkout in place, so its failure could have a different cause.

- Use the replay and background logs now captured on failure to identify any remaining miss. Compare invocation keys and observed inputs across worktrees, including the build script run.
- Reproduce any remaining difference deterministically and fix it while keeping the exact action, hit and JSON comparisons.
