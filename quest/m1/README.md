# m1: consumers waiting

## Goal

Work that `moq`, `moq.pro`, `rind`, and `kixel-ai/code` are waiting on now:
- [rust2-ffi](/ffi/README.md): [ffi-split](/quest/m1/ffi-split/README.md) (stable per-language crates over `rust2-ir`), [ffi-refs](/quest/m1/ffi-refs/README.md) (core `std_ref` ABI, extractor region rules, C backend, and lazy iterators), [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) (minimal per-language `std_ref` migration wired directly into each split crate; additive sugar split to [m2/ffi-ergonomics](/quest/m2/ffi-ergonomics/README.md)), [ffi-rs](/quest/m1/ffi-rs/README.md) (`mut-containers`, `hash-keys`, `moq-packages`), [ffi-release-lto-time](/quest/m1/ffi-release-lto-time.md), and v1 FFI correctness/runtime fixes (with [ts-decouple-ffi-ci](/quest/m0/ts-decouple-ffi-ci.md) in `m0` so `ffi/` edits stop paying for full `rust2-ts` CI).
- [driver-unify](/quest/m1/driver-unify.md): shared `rustc_private` driver launch/sysroot plumbing and parameterized MIR reachability walker ahead of `rust-pure` and `rust-wire`.
- [rust-pure](/quest/m1/rust-pure/README.md): MIR reachability verifier proving pure crates (no syscalls, timers, I/O, or OS RNG) and panic-free parsers (`--deny-panic` + optional LLVM-IR bounds proof) for `moq`, `moq.pro`, and `rind`.
- [rust-wire](/quest/m1/rust-wire/README.md): zero-config `serde` extraction + directional `wire.json` backward-compatibility lock first, followed by `axum` route extraction to OpenAPI 3.1 JSON (replacing `utoipa`/`schemars` in `moq.pro/rs/api` once runtime RBAC/audit policy decouples).
- [web](/quest/m1/web/README.md): `rust2-wasm` runtime (`unload()`, `+simd128`), `@rust2/std` Web Platform ergonomics, and Web Streams adapters so `moq` ships in browsers on WASM first (`rust2-ts` and `dom-boundary-bench` sit in [m4](/quest/m4/README.md) as an additive stretch goal).
- [rust2-release](/release/README.md): PR-based `fix`/`additive`/`breaking` release flows replacing `release-plz`.
- [vango](/quest/m1/vango/README.md): stock-`rustc` Cargo replacement, custom `--profile` support, miss/critical-path `vango explain`, consumer benchmarks, local canonical-mount seeded incremental, single-binary test linking, `vango test` (folding in `swole test`), foreign-action CAS caching, traced CI dispatch, and merge-queue verdict reuse.
- Staggered recurring repository audits ([audit-tests](/quest/m1/audit-tests.md), [audit-tree](/quest/m1/audit-tree.md)).

## Plan

- **FFI sequencing:** land [ffi-split](/quest/m1/ffi-split/README.md) first (in parallel with core [ffi-refs/references.md](/quest/m1/ffi-refs/references.md)) so per-language `Ref`/`RefMut`, [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md), `mut-containers`, `moq-packages`, and `ffi-baseline-signatures` land directly on stable per-language crates without rewriting the 50k-LOC nightly monolith twice.
- **`std` packages and ABI 2:** the per-language `std` packages are in the tree (`std-packages` retired); `main` is on unreleased ABI 2 (`0.2.0`), so breaking `@rust2/std` and binding surface changes land in place ahead of [verify-first-release-cut](/quest/m3/verify-first-release-cut.md).
- **`vango` scope:** nightly `rustc_private`, binary-rewriting, `sancov`, and lower-ROI `vango` tracks live in `m2`/`m3` so `m1` stays focused on consumer blockers and stock-`rustc` fleet-CPU wins.
