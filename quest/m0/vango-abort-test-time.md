# [S] Reduce repeated work in Vango's abort test

## Goal

Reduce the cost of [abort_tests_run_like_cargo_and_reuse_the_build](/vango/crates/vango/tests/build.rs). In [the graph timing runs](https://github.com/kixel-ai/rust2/pull/1830) on macOS, nextest marked it SLOW at 33.463 seconds in one lane and it took 21.764 seconds in another.

## Plan

Measure both bootstrap settings and the Cargo and Vango commands separately. Remove redundant work while retaining independent cold builds, the comparison against Cargo, proc macro execution and the assertion that abort tests reuse more actions. Compare the isolated test and the full lane on the same host.

## Hosts

- macos
