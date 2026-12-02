# [L] Fix warm FFI source spans and shorten C and TypeScript edit times

## Goal

A warm FFI export records the same source spans as a clean export with mbx's
default learned incremental compilation. Shorten the time from a Rust edit to
a working release C or TypeScript caller. Measure each route independently under
the [performance plan](/quest/README.md#plan), aiming for 100× or a worthwhile
gain with the remaining bottleneck measured.

## Plan

- **FFI metadata.** Replay the exporter-only body edit, reversal and null export.
  The warm `api.json` retained a previous source length for `moq-net/src/stats.rs`.
  Trace where the stale dependency metadata is produced or selected. Verify the
  fix on both `ffi-dev` and `ffi-release` with learned incremental compilation
  enabled and the full byte-for-byte warm versus clean check.
  [Reproduction and controls](https://github.com/kixel-ai/rust2/issues/1248)
- **Release C.** Building the glue archive with fat LTO took 284.41 s of the
  306.50 s body-edit route on Linux. Focus on the glue build and measure through
  the working C caller with the consumer's release profile.
  [Stage timings](/bench/generation/README.md#the-static-c-caller)
- **TypeScript.** Lowering took 2.74 s after the body edit and 2.93 s after the
  signature edit, the largest stage inside the rustc callback. Profile lowering
  on both edits and measure the full route through the TypeScript caller.
  [Callback timings](/bench/generation/README.md#typescript-after-write-reuse)

Use the [generation benchmark](/bench/generation/README.md) to compare warm
output with clean output and each edited caller's result with native Rust.
