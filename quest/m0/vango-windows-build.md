# [M] Fix vango's Windows build suite

## Goal

Make `mise exec -- quest gate just vango test --test build` pass on Windows without loosening assertions or timeouts. [PR #1727](https://github.com/kixel-ai/rust2/pull/1727) enabled the fixture's Windows named pipe and exposed three failures that also reproduce on main with only the fixture fixes.

## Plan

- Check the host proc macro using Windows DLL naming in `cross_compiles_target_units_only`.
- Trace why `worktrees_share_only_relocatable_actions` misses the sys script and the cold daemon test restores only 4 of 20 actions.
- Profile the test runner. Both the abort and shared test binary cases time out on main. `tests_run_like_cargo` took 59.7 seconds on main and timed out in the full suite. The matching driver case also reports SLOW.

## Hosts

- windows
