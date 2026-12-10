# std library wrappers and multi-package rust2-ffi exports

## Goal

Finish the `rust2-std` wrapper and multi-package export work in [rust2-ffi](/ffi/README.md) before `moq` commits to its first exported public API:
1. Check-once value wrappers (`std.Str`, `char`, `NonZero<T>`) in the remaining bindings (Dart and TypeScript), reusable mutable container handles (`std.Vec`, `std.String`, `std.Bytes`) borrowing through `RefMut<T>`, and cross-library foreign `std.Vec` ownership.
2. Splitting monolithic facades like `moq-ffi` into per-crate binding packages (`moq-net`, `moq-mux`, `moq-video`, `moq-audio`) with `default` and `all` native variants over the shared `rust2-std` runtime packages, plus cross-export tests.

Non-goals: changing [rust2-ts](/ts/README.md)'s JavaScript runtime or bundler model, or dynamically linking Rust's unstable `libstd.so` across independently versioned releases.

## Plan

Both spike reports landed ([std wrappers](/bench/ffi/rs.md) and [multi-package exports](/bench/ffi/multi-package.md)), `rust2-std` and all eight per-language `std` packages are in the tree, `value-gaps` landed in [PR #1519](https://github.com/kixel-ai/rust2/pull/1519), and Go, Python, and Kotlin check-once types landed in [PR #1518](https://github.com/kixel-ai/rust2/pull/1518) and [PR #1528](https://github.com/kixel-ai/rust2/pull/1528).

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ retire the `std-packages` sub-epic (all 8 packages' code is in tree; NuGet OIDC setup moved to [ffi-nuget-std-setup.md](/quest/m3/ffi-nuget-std-setup.md) and Dart pub.dev verification is owned by [verify-first-release-cut.md](/quest/m3/verify-first-release-cut.md)) so `moq-packages`, `std-two-exports`, `ffi-split`, and `ffi-static-wrappers` are unblocked; and let [mut-containers.md](/quest/m1/ffi-rs/mut-containers.md) own `&mut Vec`/`String`/`Bytes` handles cleanly without duplicate value-node machinery in `references.md`.
