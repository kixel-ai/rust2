# [M] Synchronize the inherited-output replay child

## Goal

The cancel sweep finishes while a live replay descendant still holds the inherited output handles and the descendant acknowledges the parent afterwards.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Synchronize child readiness and release explicitly so a slow Windows sweep cannot exhaust the child’s ten-second wait.

Under `nightly/driver/cancel/tests/`, trace `sweep.rs`, `fixture/tests/sweep.rs` and `fixture/src/main.rs` through connect, replay exit, sweep completion and acknowledgement. Confirm the source of the aborted read. Coordinate readiness while the driver runs, drain its output independently, and release the child only after success and the one-replay report. Ensure failure closes the channel and reaps the child. Exercise delayed completion and a broken variant that waits for inherited output to close. Keep a bounded failure path without extending the sleep or deadline.

## Hosts

- windows - exercise the native MSVC toolchain and test processes

## Related

- [Restore Windows driver coverage](/quest/m0/windows-driver-tests/README.md) - verifies all four fixes together
