# [S] Reduce time spent rebuilding Vango fixtures on macOS

## Goal

Reduce repeated work in [build.rs](/vango/crates/vango/tests/build.rs). During [the abort test measurements](https://github.com/kixel-ai/rust2/pull/1839), nextest flagged `cross_compiles_target_units_only` (31.973 seconds) and `explain_builds` (31.630 seconds) as SLOW. The same tests took 19.160 and 16.520 seconds in another lane.

## Plan

Measure each command in isolation and in the full lane on the same host. Separate contention from avoidable fixture work. Preserve host and target separation, build script output, execution, Cargo parity, Linux link grouping and the explain assertions on cache misses and critical paths.

## Hosts

- macos
