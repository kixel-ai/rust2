# m1: consumers waiting

## Goal

Work that `moq` (and `kixel-ai/code`) is waiting on now:
- [rust2-ffi](/ffi/README.md): [ffi-split](/quest/m1/ffi-split/README.md) (stable per-language crates over `rust2-ir`), [ffi-refs](/quest/m1/ffi-refs/README.md) (core `std_ref` ABI, extractor region rules, C backend, and lazy iterators), [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) (per-language `Ref`/`RefMut` and native borrow/error surfaces wired directly into each split crate), [ffi-rs](/quest/m1/ffi-rs/README.md) (`check-once`, `mut-containers`, `moq-packages`), and v1 FFI correctness/runtime fixes.
- [web](/quest/m1/web/README.md): shipping web runtime (`unload()`, `+simd128`, `kio-timers`), DevTools diagnostics, `@rust2/std` Web Platform ergonomics, and COOP/COEP-free `<pkg>/worker`.
- [ts-simplify](/quest/m1/ts-simplify/README.md): slimming `rust2-ts` and aligning its public crate boundaries with `@rust2/std` ABI 2 (`ReadonlyBytes`, non-slab transferable `Uint8Array<ArrayBuffer>`, `std.Call<T>`).
- [rust2-release](/release/README.md): PR-based `fix`/`additive`/`breaking` release flows replacing `release-plz`.
- [vango](/quest/m1/vango/README.md): stock-`rustc` Cargo replacement, unified profiles, local canonical-mount seeded incremental, single-binary test linking, `vango test` (folding in `swole test`), warm foreign compiler daemons/CAS, traced CI dispatch, and merge-queue verdict reuse.
- Staggered recurring repository audits (`audit-*.md`).

## Plan

- **FFI sequencing:** land [ffi-split](/quest/m1/ffi-split/README.md) first (in parallel with core [ffi-refs/references.md](/quest/m1/ffi-refs/references.md)) so per-language `Ref`/`RefMut`, [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md), `mut-containers`, `moq-packages`, and `ffi-baseline-signatures` land directly on stable per-language crates without rewriting the 50k-LOC nightly monolith twice.
- **`std` packages and ABI 2:** all eight per-language `std` packages are in the tree (`std-packages` retired); `main` is on unreleased ABI 2 (`0.2.0`), so breaking `@rust2/std` and binding surface changes land in place ahead of [verify-first-release-cut](/quest/m3/verify-first-release-cut.md).
- **Web and `vango` scope:** speculative 2026 WASM spikes (`web-spike-*`) and nightly `rustc_private`/speculative `vango` tracks live in `m2` so `m1` stays focused on consumer blockers and stock-`rustc` fleet-CPU wins.
