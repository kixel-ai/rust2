# [M] Keep nested Linux Vango builds within their test budgets

## Goal

Full-suite discovery reaches the intended timeout scenarios on high-core Linux hosts. Nested build and splice tests complete within the existing budgets.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Keep one timeout interval per discovery command. Change measured fixture scheduling and readiness only, preserving timeout and descendant cleanup assertions.

Compare `just vango test` with focused runs of `runner_times_out_a_case_and_its_descendant` and `runner_bounds_completion_gaps_and_teardown_despite_stdout`. Time nested builds, process startup, `--list` and case execution separately at normal host load. Use the observed overlap to schedule costly cases through nextest groups or weights, and synchronize descendant readiness with explicit signals before exercising the stall.

Check JUnit attributes timeouts to the intended case, verify cleanup and output during teardown, and retain a slow-discovery control for the one-interval contract in `harness/batch.rs`. Remeasure total lane time and the slow build and splice cases. Keep every case and deadline.

## Hosts

- linux - reproduce nested compiler and process contention on a high-core host

## Closes

- [#1871](https://github.com/kixel-ai/rust2/issues/1871)
