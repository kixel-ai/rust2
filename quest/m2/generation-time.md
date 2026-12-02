# [L] Fix warm FFI source spans and shorten C and TypeScript edit times

## Goal

A warm FFI export records the same source spans as a clean export with mbx's
default learned incremental compilation. Shorten the time from a Rust edit to
a working C or TypeScript caller. Measure each route independently under
the [performance plan](/quest/README.md#plan), aiming for 100× or a worthwhile
gain with the remaining bottleneck measured.

## Plan

- **FFI metadata.** Replay the exporter-only body edit, reversal and null export.
  The warm `api.json` retained a previous source length for `moq-net/src/stats.rs`.
  Trace where the stale dependency metadata is produced or selected. Verify the
  fix on both `ffi-dev` and `ffi-release` with learned incremental compilation
  enabled and the full byte-for-byte warm versus clean check.
  [Reproduction and controls](https://github.com/kixel-ai/rust2/issues/1248)
- **Dev C.** Profile API collection during export and the recompilation of
  `moq-net` and its dependents in the glue build. Before the linker change,
  export took 26.13 s and the build took 28.85 s after a body edit. After a
  signature edit they took 23.04 s and 38.15 s. Measure both stages separately.
  [Stage timings](/bench/generation/README.md#the-static-c-caller)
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

Decisions that constrain the remaining work:

- The Lean and TypeScript drivers enable incremental compilation for their own
  checks unless the caller specifies otherwise. This leaves the host's Cargo
  settings in place. [Driver decision](https://github.com/kixel-ai/rust2/pull/1109)
- The export check emits metadata with the flags its leaf proofs need. The glue
  produces code with the consumer's profile. Keep their builds separate and
  preserve the proofs in dev exports.
  [Build decision](https://github.com/kixel-ai/rust2/pull/1125#issuecomment-7264647067)
- The maintainer kept API collection and dev glue compilation open after the
  FFI signature-edit gains landed.
  [FFI decision](https://github.com/kixel-ai/rust2/pull/1149#issuecomment-7301812935)
- Land the measured Lean and C improvements while this quest tracks the default
  mbx metadata failure. Strict verification still covers every exported byte.
  [Scope decision](https://github.com/kixel-ai/rust2/pull/1244#issuecomment-7354558917)
