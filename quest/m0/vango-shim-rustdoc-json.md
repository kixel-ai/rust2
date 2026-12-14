# [S] Fix the intermittent extra action on rustdoc JSON restore

## Goal

In `vango-shim`'s `rustdoc_json_restores_in_another_worktree`, the second JSON worktree restores all seven actions and produces the same docs as uncached rustdoc.

## Plan

[Pipeline CI](https://github.com/kixel-ai/rust2/pull/1728) reported eight actions and ten local hits instead of seven and eleven. [The replay regression](https://github.com/kixel-ai/rust2/pull/1805) reproduced those counts by moving the HTML checkout. The registry dependency's metadata had recorded a directory probe of the old checkout. The original test left that checkout in place, so its failure could have a different cause.

The unchanged replay passed with Cargo `-j1` and `-j4` in either order. Changing only `VANGO_FIXTURE` missed on app JSON. Changing only `HOST_CC` missed on the build script run. Both gave the same counts as the historical failure.

- On the next unchanged failure, inspect the assertion's stored action and invocation keys, input deltas, Cargo logs and background log. A repeated output with a different invocation needs a comparison of keyed arguments, tools and environment. For the same invocation, reproduce the reported input change.
- Fix the demonstrated cause while keeping the exact action, hit and JSON comparisons.
