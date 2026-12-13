# [S] Cut the cost of comparing Vango's unit graphs with Cargo

## Goal

Reduce the time spent in [unit_graph_matches_cargo](/vango/crates/vango/tests/graph.rs) without dropping a graph comparison. In [the xtask port](https://github.com/kixel-ai/rust2/pull/1759) this single test took 35.247 seconds on macOS and outlasted every other test in a 170-test run.

## Plan

Measure the 20 Cargo and Vango command pairs separately, including repeated toolchain discovery and fixture setup. Remove repeated setup where inputs are identical, retaining the real Cargo oracle and checking every unit, dependency and root. Compare the isolated test and the whole Vango lane before and after on the same host. Verify a changed unit still fails.

## Hosts

- macos
