# [L] Shorten C and TypeScript edit times

## Goal

Shorten the time from a Rust edit to a working C or TypeScript caller. Measure
each route independently under the [performance plan](/quest/README.md#plan),
aiming for 100× or a worthwhile gain with the remaining bottleneck measured.

## Plan

- **Dev C.** Once mbx gives moq's crates their own incremental state, a body
  edit took 11 to 21 CPU s to export and 11 to 24 to build the glue, each
  recompiling moq-net and every crate above it, since a body edit changes
  moq-net's metadata. Profile API collection in the export, which the trait
  solver dominates, and look for a glue build that relinks instead of
  recompiling the dependents ([rust-lang/rust#151265](https://github.com/rust-lang/rust/issues/151265)).
  [Steady-state timings](/bench/generation/README.md#incremental-checks-under-mbx-and-the-release-glue)
- **Release C.** The glue crate's fat-LTO build took 367 s wall: 76 s optimizing
  its own codegen unit, then 108 s optimizing and 133 s generating the merged
  module, each on one thread. More codegen units in the glue did not shorten it.
  Cutting it further changes the consumer's profile or what the glue exports.
  [Release glue profile](/bench/generation/README.md#incremental-checks-under-mbx-and-the-release-glue)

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
