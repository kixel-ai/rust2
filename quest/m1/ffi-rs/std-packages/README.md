# Per-language std binding packages

## Goal

Each binding language has one prefix-free `std` package that holds what is the same in every export: the types and helpers of `rust2-std`. It names no family's C symbol. Two exports in one app then agree on `std.Bytes`, `std.Duration`, and the rest, and a raw-source Kotlin build carries one `FastNative.kt`. rust2 publishes each package at each version of the runtime crate across every registry. A family's binding depends on the compatible ABI line, and the binding stops writing that runtime under its own prefix.

## Plan

- A shared type reaches the library that owns a value through that value's owner vtable, never through a family's `<prefix>_buf_free`. Where a language must call a C function to free, it calls the one the value's owner names.
- The pattern each package follows, which `@rust2/std` set for npm, whose JSR bindings import it from npm ([TypeScript (web)](/ffi/README.md#typescript-web), [The std packages](/ffi/release/README.md#the-std-packages)):
  - Its source lives in `ffi/runtime/` beside the family runtime, and `rust2-ffi --std <dir>` writes it as a package into `<dir>/<language>`, so the exporter is the one place that knows its layout.
  - It takes its version from `ffi/runtime/std/Cargo.toml`: `0.<ABI>.<patch>`. A change to a package that keeps the ABI bumps the crate's patch version. A change to what a family's runtime reaches of it bumps the ABI.
  - A family's generated binding depends on `^<version>` of the one it was generated with, by the registry's own dependency mechanism, and no longer writes those types itself. Where the registry can, it is a peer dependency, as on npm, so an app holds one copy, whose types every export's values share.
  - rust2's own tests install the in-tree copy where the language's package manager would put it, and the release builder packs it beside each binding package for the consumers to install, so neither waits on a registry.
  - `ffi/release/package.py std` packs it, and [`std.yml`](/.github/workflows/std.yml) publishes each version once from main, skipping one a registry holds with the same files and failing on one it holds with others.
- Coordinate the type list with [mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md), and [check-once types](/quest/m1/ffi-rs/check-once.md), which add `std.*` types.

Decided 2026-11-29 (maintainer, [kixel-ai/rust2#1123](https://github.com/kixel-ai/rust2/pull/1123) pick):

- ✅ rust2 publishes the `std` binding packages once per ABI number across all eight registries, so unrelated families share `std` types (rejected: each family publishes its own copy under its own namespace).

Decided 2026-11-30 (maintainer, /quest-run):

- ✅ Name the runtime crate `rust2-std`, and name its binding packages and namespace after it (`@rust2/std`, `Rust2Std`, `std.Bytes`), keeping `rs.` only as a short alias where `std` clashes, such as C++'s `std` namespace (rejected: `rust2-code`; keep `rust2-rs`; rename the Rust crate only).

Decided 2026-12-01 (maintainer, [version and ABI](https://github.com/kixel-ai/rust2/pull/1147#issuecomment-7302143343), [publish environment](https://github.com/kixel-ai/rust2/pull/1147#issuecomment-7300937545)):

- ✅ Publish every std package at the crate's version, `0.<ABI>.<patch>`, from the main-only `release` environment (supersedes one release per ABI; rejected independent language versions).
