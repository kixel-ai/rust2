# Per-language std binding packages

## Goal

Each binding language has one prefix-free `std` package that holds what is the same in every export: the types and helpers of `rust2-std`. It names no family's C symbol. Two exports in one app then agree on `std.Bytes`, `std.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`. rust2 publishes each package on the `0.<ABI>` version line across every registry, advancing per-language patch versions independently for language-specific fixes. A family's binding depends on it by `0.<ABI>` with a minimum compatible patch from the language package it targets, and stops writing that runtime under its own prefix.

## Plan

- A shared type reaches the library that owns a value through that value's owner vtable, never through a family's `<prefix>_buf_free`. Where a language must call a C function to free, it calls the one the value's owner names.
- Follow the C package's pattern, in [`ffi/release/README.md`'s std packages](/ffi/release/README.md#std-packages): each language's package takes the `rust2-std` crate's version and adds its files to `STD_FILES` in `ffi/release/package.py`, whose digests the crate's `packages.json` holds, `package.py std` writes it from the checkout's runtime, `.github/workflows/std.yml` publishes it at each crate version in the `release` environment, an export's package requires the version of the checkout that built it, and rust2's tests and the builder's consumers use the in-tree package.
- Coordinate the type list with [mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md), which add `std.*` types.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ rust2 publishes shared `std` binding packages across all eight registries, so unrelated families share `std` types (rejected: each family publishes its own copy under its own namespace). The once-per-ABI publishing cadence from this decision is superseded by the 2026-12-02 independent-patch decision below.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

Decided 2026-12-01 (maintainer, /quest-run, on [kixel-ai/rust2#1146](https://github.com/kixel-ai/rust2/pull/1146#issuecomment-7300936810)):

- ✅ Every language's std package takes the `rust2-std` crate's version (`0.<ABI>.<patch>`, as decided on [kixel-ai/rust2#1145](https://github.com/kixel-ai/rust2/pull/1145), which supersedes this comment's major = ABI), and a change to any std package's files releases a new crate version on that ABI line (rejected: each language's own `<ABI>.<minor>.0` in `ffi/release/std.json`; one version per ABI, published once). Superseded by the 2026-12-02 independent-patch decision below.
- ✅ `std.yml`'s package jobs run in the main-only `release` environment the crates.io publish uses (rejected: no environment; a separate `std` environment; bundling the headers into each export's archive).

Decided 2026-12-02 (maintainer, /quest-import, [kixel-ai/rust2#1252](https://github.com/kixel-ai/rust2/issues/1252)):

- ✅ Per-language `std` packages share only `0.<ABI>` with `rust2-std` and advance their patch versions independently for language-specific fixes. Generated bindings declare a minimum compatible version (`>=0.<ABI>.<patch>, <0.<ABI+1>.0` or each registry's equivalent) derived from the language package they target, keeping the shared ABI check and single-runtime rule (rejected: tie every language package to `rust2-std`'s full `0.<ABI>.<patch>` version).
