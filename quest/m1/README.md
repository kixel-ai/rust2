# m1: consumers waiting

## Goal

Work that `moq`, `moq.pro`, `rind`, and `kixel-ai/code` are waiting on now:
- [rust2-ffi](/ffi/README.md): [ffi-refs](/quest/m1/ffi-refs/README.md) (core `std_ref` ABI, extractor region rules, C backend, and lazy iterators), [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) (non-web per-language `std_ref` migrations wired directly into each split crate; TypeScript moved to [m0/web](/quest/m0/web/README.md); additive sugar split to [m2/ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md)), [ffi-boundary](/quest/m1/ffi-boundary/README.md) (direct Python/Kotlin Rust glue, C++/Go check-once parity, and core/per-binding runtime perf), [mir-facts](/quest/m1/mir-facts/README.md) (use, protect and test the facts the export proves), [ffi-rs](/quest/m1/ffi-rs/README.md) (`mut-containers`), [ffi-release-lto-time](/quest/m1/ffi-release-lto-time.md), and v1 FFI correctness/runtime fixes.
- [rust2-release](/release/README.md): PR-based `fix`/`additive`/`breaking` release flows replacing `release-plz`.
- [vango](/quest/m1/vango/README.md): shared caching/execution core with `vango-shim`, parallel & affected test execution, prelink/splice hardening, foreign-action CAS caching, traced CI dispatch, and merge-queue verdict reuse.
- Staggered recurring repository audits ([audit-tests](/quest/m1/audit-tests.md), [audit-tree](/quest/m1/audit-tree.md)).

## Plan

- **FFI sequencing:** land ffi-split first (in parallel with [ffi-refs](/quest/m1/ffi-refs/README.md)'s C `std_ref` twins) so per-language `Ref`/`RefMut`, [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md), `mut-containers` and `ffi-baseline-signatures` land directly on stable per-language crates without rewriting the 50k-LOC nightly monolith twice.
- **`std` packages and ABI 2:** the per-language `std` packages are in the tree (`std-packages` retired); `main` is on unreleased ABI 2 (`0.2.0`), so breaking `@rust2/std` and binding surface changes land in place ahead of [verify-first-release-cut](/quest/m3/verify-first-release-cut.md).
- **`vango` scope:** `m1` holds stock-`rustc` fleet-CPU wins (including local `vango test`), while upstream-blocked and warm-worker tracks live in `m3`.
