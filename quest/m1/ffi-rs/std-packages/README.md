# Per-language std binding packages

## Goal

Each binding language has one prefix-free `std` package that holds what is the same in every export: the types and helpers of `rust2-std`. It names no family's C symbol. Two exports in one app then agree on `std.Bytes`, `std.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`. rust2 publishes each package once per `rust2_std::ABI` number across every registry. A family's binding depends on it by ABI number, and the binding stops writing that runtime under its own prefix.

## Plan

- A shared type reaches the library that owns a value through that value's owner vtable, never through a family's `<prefix>_buf_free`. Where a language must call a C function to free, it calls the one the value's owner names.
- Follow the C package's pattern, in [`ffi/release/README.md`'s std packages](/ffi/release/README.md#std-packages): each language's package carries its own version in `ffi/release/std.json`, whose major is the ABI, `package.py std` writes it from the checkout's runtime, `.github/workflows/std.yml` publishes each version once, an export's package requires the version of the checkout that built it, and rust2's tests and the builder's consumers use the in-tree package.
- Coordinate the type list with [mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md), which add `std.*` types.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ rust2 publishes the `std` binding packages once per ABI number across all eight registries, so unrelated families share `std` types (rejected: each family publishes its own copy under its own namespace).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).
