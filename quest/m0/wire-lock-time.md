# [M] Keep wire lock tests inside the Linux deadline

## Goal

Both wire lock tests and the isolated ecosystem fixture finish under the existing 60-second deadline with unchanged schemas and oracle coverage.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Measure nested generation, build contention and native oracle execution separately. Remove work only where the effective inputs match.

Run `NEXTEST_TEST_THREADS=1 nix develop --command quest gate just driver test -E 'package(rust2-wire-driver) & binary(lock)'` and isolate `ecosystem::native_ecosystem`. Profile the generated workspace, Cargo locks, feature changes and repeated `lock`, `check` and `cargo run` invocations in `nightly/driver/wire/tests/lock/ecosystem.rs`. Compare with ordinary suite scheduling.

Reuse stable prerequisites or combine redundant probes without sharing mutable lockfiles across cases. Keep both `serde` and `serde-human-readable`, all native comparisons, directional failures on switching features both ways and changed-field controls. Demonstrate that stale generated data fails. Report before and after phase costs and full binary time.

## Hosts

- linux - reproduce the x86-64 lock lane
- x86_64 - match the original test budget measurement

## Closes

- [#1877](https://github.com/kixel-ai/rust2/issues/1877)
