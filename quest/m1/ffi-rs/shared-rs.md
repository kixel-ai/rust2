# [L] Shared rs runtime package

## Goal

Every [rust2-ffi](/ffi/README.md) export shares one `rs` runtime instead of vendoring its own under its prefix. That means one `rs` Rust crate compiled once into each native library, and one prefix-free `rs` binding package per language. Two exports in one app then agree on `rs.Bytes`, `rs.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`.

## Plan

[The multi-package report](/bench/ffi/multi-package.md#the-shared-rs-package) measured and designed this:

- `ffi/runtime/rt.rs` and `rt/` become a crate that each export's glue depends on, so a library's borrow table, thread ids, nurseries, and future executor exist once, even when its crates' glue compiles apart.
- One binding package per language, holding only what is the same in every export and naming no family's C symbol:
  - `@rust2/rs` (web, Node, React Native)
  - Maven `rs`, with `FastNative.kt` only in raw-source builds, as `ffi/release/package.py` already does against `android.jar`
  - SwiftPM `Rust2RS`, over a C module of `rs.h`'s types
  - Python `rust2_rs`
  - Go `rt`, pure Go, with the cgo link staying per family
  - Dart `rust2_rs`
  - C# `Rust2.Rs`
  - C and C++ `rs.h` / `rs.hpp`, with `rs_*` C types and family-prefixed functions
- `rs` carries an ABI number. Each library exports it, and each binding checks it once at load, failing loudly on a mismatch.
- `Buf.owner` points at a header whose first field is the owning library's vtable. A library takes its own owner after one pointer comparison, and wraps a foreign one in a `Bytes` whose drop calls the owner's `free`. `Buf` keeps its 24-byte layout. A foreign `rs.Vec` stays opaque and dispatches growth, reallocation, and drop to its owner. On the web, families are separate WebAssembly instances, whose pointers and function-table indices mean nothing to each other. So the binding keeps each value's source instance, copies into the destination's memory when they differ, and leaves the drop to the source.
- Coordinate the type list with [rs.* std wrappers](/bench/ffi/rs.md) and its follow-up quests ([mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md)), which define the `rs.*` types it exports.
- Prove it with two exports from unrelated facades in one process per language: an `rs.Bytes` one returns crosses into the other and drops through its owner, which the tests check by address and drop count. On the web, check byte equality across instances, and that the source dropped its buffer.

## Waiting

- Maintainer: who publishes the `rs` binding packages?
  - rust2 publishes them once per `rs` ABI number (Recommended) - unrelated families share `rs` types, and rust2 owns release jobs for eight registries
  - Each family publishes its own copy under its own namespace - no new rust2 release jobs, but two families' `rs.Bytes` never interoperate
- Maintainer: how does an owned buffer cross between two families' libraries?
  - Owner header with the owning library's vtable (Recommended) - zero-copy, with no change to `Buf`'s layout; one compare on the own-library path
  - A `free` field added to `Buf` - zero-copy and explicit, but a C ABI change that grows every `Buf` by 8 bytes
  - The binding tags each value with its library and copies across families - no native change, but a copy per crossing, and C and C++ callers have no binding layer to tag

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - the first consumer of a shared `rs`
- [Shrink rust2-ffi binding packages](/quest/m1/ffi-size/README.md) - the runtime's size moves into one shared package
