# [M] Reduce Windows shim integration test time

## Goal

Keep the real MSVC compiles, cache replays, and uncached comparisons in the shim integration suite while cutting the time Windows spends running them.

## Plan

[The Windows runtime fix](https://github.com/kixel-ai/rust2/pull/1789) saw nextest report `another_worktree_hits_every_crate`, `changed_inputs_miss_and_reverts_hit`, and `build_script_with_a_build_dependency_stays_fresh` as slow in the suite, and `rustdoc_json_restores_in_another_worktree` in a focused run. Time each child of the fixture's `run` under `just vango test`. In one focused 22 s worktree run the first build took 12.65 s and the first app launch 4.58 s, compared with 1.29 s for replay and 41 ms to launch the restored app. Separate Windows process startup from compile, link, and daemon work before optimizing. Compare focused and suite runs without changing nextest's threshold.

## Hosts

- windows
