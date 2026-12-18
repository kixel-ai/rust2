# [M] Verify the Windows profile ranking and replay

## Goal

The lite text profile reports the correct ranked generic hints on Windows and replays byte for byte without recompiling.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Establish whether `codec::encode` falls below the display cutoff or is missing before changing the assertion.

Run `text_replays` in `nightly/driver/lite/tests/profile.rs` against the full JSON report for the same fixture, target and flags. Compare symbols, attribution, scores and cutoff with Unix, including `codec::render`. Fix lost or misattributed entries in collection. For a genuine rank difference, derive the text expectation from the verified ordering and still check the full report’s encode hint and source position. Retain all headings, path normalization, and the warm replay check. Show that dropping the hint fails.

## Hosts

- windows - exercise the native MSVC toolchain and test processes

## Related

- [Restore Windows driver coverage](/quest/m0/windows-driver-tests/README.md) - verifies all four fixes together
