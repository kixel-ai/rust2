# std library wrappers and multi-package rust2-ffi exports

## Goal

Finish the `rust2-std` wrapper and multi-package export work in [rust2-ffi](/ffi/README.md) before `moq` commits to its first exported public API:
1. Reusable mutable container handles (`std.Vec`, `std.String`, `std.BytesMut`) borrowing through `RefMut<T>`, beside the check-once value wrappers (`std.Str`, `char`, `NonZero<T>`) every binding has, and [Python's and Kotlin's hashable `Key`](/quest/m1/ffi-rs/hash-keys.md) for hash collection keys neither language can hash natively.
2. Splitting monolithic facades like `moq-ffi` into per-crate binding packages (`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) with `default` and `all` native variants over the shared `rust2-std` runtime packages.

Non-goals: changing [rust2-ts](/nightly/ts/README.md)'s JavaScript runtime or bundler model, or dynamically linking Rust's unstable `libstd.so` across independently versioned releases.

## Plan

Both spike reports landed ([std wrappers](/bench/ffi/rs.md) and [multi-package exports](/bench/ffi/multi-package.md)), `rust2-std` and the per-language `std` packages are in the tree, `value-gaps` landed in [PR #1519](https://github.com/kixel-ai/rust2/pull/1519), and Go, Python, Kotlin, and TypeScript check-once types landed in [PR #1518](https://github.com/kixel-ai/rust2/pull/1518), [PR #1528](https://github.com/kixel-ai/rust2/pull/1528), and [PR #1624](https://github.com/kixel-ai/rust2/pull/1624).

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit and portfolio audit): ✅ retire the `std-packages` sub-epic, drop `std-two-exports` and `std-foreign-vec` (no multi-facade process exists today), cut C#/Dart/React Native in delete-unused-ffi-targets, keep `moq-packages` per-crate split and `default`/`all` native variants, and let [mut-containers.md](/quest/m1/ffi-rs/mut-containers.md) own `&mut Vec`/`String`/`Bytes` handles cleanly without duplicate value-node machinery in `references.md`.
