# [L] Export std values rust2-ffi refuses today

## Goal

rust2-ffi exports, in every binding, the std values it refuses today: `HashMap`,
`HashSet`, `VecDeque`, `BinaryHeap`, and `SmallVec` as the language's own collections;
`Arc<T>` of an exported type as that type's handle; `i128`, `NonZero<u128>`, and
`NonZero<i128>`; a `[T; N]` parameter of any element; `Option<Option<T>>`; a `Result` inside
another type and `Result<T, ()>`; and `&mut self` on an all-`pub` record or data enum.

## Plan

Decided 2026-12-07 (maintainer, `/quest-run`): this quest starts without waiting on the std packages' first registry publishes, as for ffi-refs/references, since only those publishes remain there (rejected: keeping the std-packages epic as a blocker).

From the [rs.* spike](/bench/ffi/rs.md)'s answers: a value Rust passes by value or returns
crosses as the language's own type, eagerly, as a record's fields do today, so none of
these needs a handle or disposal.

- Collections copy as the language's own only where it keeps Rust's semantics: a map or
  set crosses as a native one only when the native key equality is Rust's `Eq` and, for
  `BTreeMap` and `BTreeSet`, its order; otherwise as today's ordered list of pairs or items,
  as a `BTreeMap<String, VideoConfig>`'s keys `é` and `e\u{0301}` must stay apart where a
  Swift `Dictionary` would merge them. Only a `&mut` of one crosses as a handle, under
  [mut-containers](/quest/m1/ffi-rs/mut-containers.md).
- `i128` crosses as `rs.I128` where no native type is 128-bit, beside today's `u128`, and
  `NonZero<u128>` and `NonZero<i128>` as a checked `NonZero` wrapper over each, which
  rejects zero where it converts, never in a call.
- A `[T; N]` parameter is checked for its length once, where it converts.
- `Option<Option<T>>` is a nullable of `rs.Option<T>`, so only the inner level wraps.
- A `Result` at a function's top stays as each language does today (thrown in Kotlin,
  Python, Swift, Dart, and C#; Go's `error`; a value in C, C++, and TypeScript); a `Result`
  inside another type is `rs.Result<T, E>`, and `Result<T, ()>` throws or returns the
  runtime's unit error.
- `&mut self` on a record or data enum writes back the caller's copy, as an opaque value's does, only in a sync infallible non-JNI call whose borrow does not escape; `async`, `Result`-returning, and JNI `&mut self` methods (and any whose borrow a future keeps) take a `RefMut<T>` under [Ref and RefMut](/quest/m1/ffi-refs/references.md), which mutates in place, and one returning a borrow of the record stays refused, as the [Ref and iterator spike](/bench/ffi/refs.md) settled.
- Differential tests against native Rust for each, in the api fixture.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), so this quest's `rs.*` types are `std.*`, keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

## Audit

- deps

## Related

- [Per-language std packages](/quest/m1/ffi-rs/std-packages/README.md) - where `std.Option`, `std.Result`, and `std.I128` live; the packages' code is in the tree, and only the first NuGet publish and the first automated pub.dev publish remain, which this quest does not need
