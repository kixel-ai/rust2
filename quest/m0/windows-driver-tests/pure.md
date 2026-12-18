# [M] Distinguish missing LLVM columns from lost panic locations

## Goal

The pure driver identifies both Windows panic paths with the precise source positions the compiler supplies.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Compare the compiler’s locations with the rendered notes before permitting an unknown column. Keep every available column exact.

Trace `panic_paths` in `nightly/driver/pure/tests/check.rs` from `decode` and `first` through the pinned Windows LLVM representation and location conversion. Compare a Unix emission from the same source. Recover any available column lost by the driver. Only where LLVM actually supplies no column, check the explicit unknown marker for that note. Keep the two function names, files, lines 38 and 43, and exact column 2 where emitted. Reject a wrong known column and a missing path.

## Hosts

- windows - exercise the native MSVC toolchain and test processes

## Related

- [Restore Windows driver coverage](/quest/m0/windows-driver-tests/README.md) - verifies all four fixes together
