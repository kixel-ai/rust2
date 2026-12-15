# [M] Add nextest-class test runner ergonomics and replace deprecated libtest --logfile

## Goal

Close the key `cargo-nextest` runner gaps in `vango test` — replacing deprecated libtest `--logfile` parsing, adding filterset expressions (`-E`), opt-in retries, CI partitioning, and slow-test warnings — so large external test suites (`tokio`, `quinn`) can adopt `vango test` cleanly.

Non-goals: duplicating `nextest`'s TOML config file format, or weakening `vango test`'s default sandbox/preload isolation.

## Plan

- **Replace deprecated libtest `--logfile` dependence (`vango/src/harness/batch.rs:362, 389-433`):**
  - Replace unstructured `--logfile` text parsing and exact warning-prefix stripping with a durable structured boundary protocol (or libtest JSON where available, with a clean fallback).
- **`nextest`-class CLI ergonomics (`vango/src/harness/`):**
  - Add filterset expressions (`-E`), opt-in `--retries <N>` for flaky external suites, CI partitioning (`--partition count:M/N` and `hash:M/N`), and slow-test warnings distinct from hard `--timeout` termination.
- **Verify:** integration tests checking filterset, retry, partition, and slow-warning parity against `cargo nextest` on multi-target fixture suites.

## Required

- [Parallelize vango test targets, fix verdict env keys, and add --host mode](/quest/m1/vango/parallel-tests-and-verdicts.md) - builds on the parallel cross-target scheduler and canonical test environment
