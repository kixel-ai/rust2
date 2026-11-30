# [L] Shared rs runtime package

## Goal

Every [rust2-ffi](/ffi/README.md) export shares one `rs` runtime instead of vendoring its own under its prefix. That means one `rs` Rust crate compiled once into each native library, and one prefix-free `rs` binding package per language. Two exports in one app then agree on `rs.Bytes`, `rs.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`.

## Plan

[The multi-package report](/bench/ffi/multi-package.md#the-shared-rs-package) measured and designed this.

Done: the Rust runtime is the `rust2-rs` crate (`ffi/runtime/rs/`), which an export writes as `rs/` and its glue depends on. Every returned buffer's owner starts with its library's `Vtable` (`abi`, `free`, `share`, `view`), a foreign owner is taken zero-copy and freed through it, and each library exports `<prefix>_rs_abi` (ABI 1). `ffi/tests/owner.rs` checks the crossing against a stand-in library. What remains:

- One `rust2-rs` package for every glue crate a library links, so its borrow table, thread ids, nurseries, and future executor exist once even when its crates' glue compiles apart: today each export writes its own `rs/`, whose version hashes that export's sources.
- Each binding checks `<prefix>_rs_abi` once at load, failing loudly on a mismatch.
- One binding package per language, holding only what is the same in every export and naming no family's C symbol:
  - `@rust2/rs` (web, Node, React Native)
  - Maven `rs`, with `FastNative.kt` only in raw-source builds, as `ffi/release/package.py` already does against `android.jar`
  - SwiftPM `Rust2RS`, over a C module of `rs.h`'s types
  - Python `rust2_rs`
  - Go `rt`, pure Go, with the cgo link staying per family
  - Dart `rust2_rs`
  - C# `Rust2.Rs`
  - C and C++ `rs.h` / `rs.hpp`, with `rs_*` C types and family-prefixed functions
- A foreign `rs.Vec` stays opaque and dispatches growth, reallocation, and drop to its owner. On the web, families are separate WebAssembly instances, whose pointers and function-table indices mean nothing to each other. So the binding keeps each value's source instance, copies into the destination's memory when they differ, and leaves the drop to the source.
- Coordinate the type list with [rs.* std wrappers](/bench/ffi/rs.md) and its follow-up quests ([mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md)), which define the `rs.*` types it exports.
- Prove it with two exports from unrelated facades in one process per language: an `rs.Bytes` one returns crosses into the other and drops through its owner, which the tests check by address and drop count. On the web, check byte equality across instances, and that the source dropped its buffer.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ rust2 publishes the `rs` binding packages once per `rs` ABI number across all eight registries, so unrelated families share `rs` types (rejected: each family publishes its own copy under its own namespace).
- ✅ Owned buffers cross between two families' native libraries through an owner header with the owning library's vtable, keeping `Buf`'s 24-byte layout zero-copy with one pointer compare on the own-library path (rejected: add a `free` field to `Buf`; tag and copy across families in the binding).

## Waiting

- Maintainer: How should every glue crate one native library links (the per-crate split in [moq-packages](/quest/m1/ffi-rs/moq-packages.md)) share one `rust2-rs` package? Today each export writes its own `rs/`, whose version hashes that export's sources, so two exports' glue would get two runtimes and two borrow tables in one library.
  - One exporter run writes one `rs/` that every crate's glue in the family depends on (Recommended) - matches the decided one-library-per-family layout and needs no registry
  - Publish `rust2-rs` to crates.io per `rs` ABI number - lets unrelated builds share it too, but adds a release step and pins the glue to a published runtime

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - the first consumer of a shared `rs`
- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - the runtime's size moves into one shared package
