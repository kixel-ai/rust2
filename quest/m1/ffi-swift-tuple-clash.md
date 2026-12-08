# [S] Key Swift noncopyable tuple structs by Swift element layout

## Goal

Key Swift's noncopyable tuple-struct collection, emission, and lookup by Swift element layout (preserving existing unambiguous names via the surface lock and deterministically disambiguating collisions without changing C layouts) so clashing object-holding tuples compile and work together in one export. Non-goals: changing C ABI tuple names or layouts, or altering Swift native tuples that hold only copyable values.

## Plan

Decided 2026-12-08 (maintainer, `/quest-import` on [#1537](https://github.com/kixel-ai/rust2/issues/1537)): ✅ plan in `m1` before `moq` locks v1 because disambiguating colliding tuple struct names touches Swift's locked surface (rejected: closing as a loud compile error).

Root cause (widened by [#1519](https://github.com/kixel-ai/rust2/pull/1519) crossing scalar-keyed `HashMap` as Swift `Dictionary` and supporting fixed-size arrays):

- Swift cannot place a `~Copyable` exported object inside a native Swift tuple, so `ffi/src/swift.rs` emits a `@frozen public struct ...: ~Copyable` for each such tuple.
- `ffi/src/swift.rs` currently keys both collection (`tuples: BTreeMap<String, Vec<Type>>` at `swift.rs:1024-1055`) and lookup (`self.class(&abi.tuple(elements))` at `swift.rs:604` and `1189`) by `abi.tuple(elements)` (`ffi/src/abi.rs:1349`). Because `abi.tuple` uses `self.key(e)`, `Vec<T>`, `[T; N]`, `HashMap`, `BTreeMap`, and `Vec<(K, V)>` all spell as `vec_...`, so exporting both `(Counter, Vec<u32>)` and `(Counter, [u32; 2])` (or `(Counter, HashMap<u32, String>)` and `(Counter, BTreeMap<u32, String>)`) overwrites one entry in `tuples` and fails the Swift compile.

Implementation:

- Key Swift's noncopyable tuple collection, emission, and type/conversion lookup by Swift element layout (or normalized Swift-distinct tuple key) rather than the C stem, keeping C tuple struct names and layouts unchanged.
- Preserve existing unambiguous Swift tuple struct names where no collision occurs, reserve names via `self.claim`, and give colliding Swift tuple structs distinct surface-lock keys (such as `tuple <spell> / as <swift layout>`, matching `lock::exception` in `ffi/src/lock.rs:120-131`, since `Abi::spell` delegates non-tuple elements to `Abi::key` and otherwise overwrites colliding keys) while indexing Swift-only structs emitted for whole tuple returns in `ffi/src/lock.rs` as well. Allocate deterministic, export-order-independent names on collisions.
- Add fixture exports covering both `(Object, Vec<T>)` beside `(Object, [T; N])` and `(Object, HashMap<K, V>)` beside `(Object, BTreeMap<K, V>)` / `(Object, Vec<(K, V)>)` (including a whole tuple return), verify both compile and round-trip in Swift, and add a unit test confirming the disambiguated colliding pair's locked names stay identical when export order changes.

## Closes

- [#1537](https://github.com/kixel-ai/rust2/issues/1537)
