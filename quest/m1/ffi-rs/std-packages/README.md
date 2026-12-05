# Per-language std binding packages

## Goal

Each binding language has one prefix-free `std` package that holds what is the same in every export: the types and helpers of `rust2-std`. It names no family's C symbol. Two exports in one app then agree on `std.Bytes`, `std.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`. rust2 publishes each package on the `0.<ABI>` version line across every registry, advancing per-language patch versions independently for language-specific fixes. A family's binding depends on it by `0.<ABI>` with a minimum compatible patch from the language package it targets, and stops writing that runtime under its own prefix.

## Plan

- A shared type reaches the library that owns a value through that value's owner vtable, never through a family's `<prefix>_buf_free`. Where a language must call a C function to free, it calls the one the value's owner names.
- Follow the C package's pattern, in [`ffi/release/README.md`'s std packages](/ffi/release/README.md#std-packages): each language's package adds its files to `STD_FILES` and its own `0.<ABI>.<patch>` version to `ffi/release/std.json`, which `package.py std --check` holds to the std ABI's line and to a new patch for a changed released package, `package.py std` writes it from the checkout's runtime, `.github/workflows/std.yml` publishes each new version in the `release` environment when a maintainer dispatches it, an export's package requires at least the version of the checkout that built it, up to the next ABI, and rust2's tests and the builder's consumers use the in-tree package.
- Coordinate the type list with [mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md), which add `std.*` types.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ rust2 publishes shared `std` binding packages across all eight registries, so unrelated families share `std` types (rejected: each family publishes its own copy under its own namespace). The once-per-ABI publishing cadence from this decision is superseded by the 2026-12-02 independent-patch decision below.

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

Decided 2026-12-01 (maintainer, /quest-run, on [kixel-ai/rust2#1146](https://github.com/kixel-ai/rust2/pull/1146#issuecomment-7300936810)):

- ✅ `std.yml`'s package jobs run in the main-only `release` environment the crates.io publish uses (rejected: no environment; a separate `std` environment; bundling the headers into each export's archive).

Decided 2026-12-02 (maintainer, /quest-import, [kixel-ai/rust2#1252](https://github.com/kixel-ai/rust2/issues/1252)):

- ✅ Per-language `std` packages share only `0.<ABI>` with `rust2-std` and advance their patch versions independently for language-specific fixes. Generated bindings declare a minimum compatible version (`>=0.<ABI>.<patch>, <0.<ABI+1>.0` or each registry's equivalent) derived from the language package they target, keeping the shared ABI check and single-runtime rule (rejected: tie every language package to `rust2-std`'s full `0.<ABI>.<patch>` version).

Decided 2026-12-04 (maintainer, /quest-run, on [kixel-ai/rust2#1309](https://github.com/kixel-ai/rust2/pull/1309#issuecomment-7418566058)), for Go only:

- ✅ Go's std module is `rust2.kixel.ai/std`, a vanity path whose `go-import` page names this repository's `ffi/runtime/go/std` with Go 1.25's subdirectory field, tagged with that subdirectory as prefix (rejected: the bare `github.com/kixel-ai/rust2/...` path; shipping std in each export's GOPROXY artifact).
- ✅ Its major version is the ABI, `v1.<patch>.0` at `rust2.kixel.ai/std` and `vN.<patch>.0` at `/vN` for ABI N≥2, in place of `0.<ABI>.<patch>`, as Go bounds a requirement by its major path alone. A binding requires exactly its rust2 checkout's version, since Go reads a required version's `go.mod` even where it selects a newer one (rejected: a per-ABI path such as `.../std/abi1` at `0.<ABI>.<patch>`).
