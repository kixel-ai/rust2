# [S] Check generated JS glue and runtime protocol at load across Node, Web, and React Native

## Goal

Fold each JS binding's generated glue and runtime protocol into its load-time contract check (following Kotlin and Python), so mismatched generated TypeScript and native or Wasm builds with the same C header fail loudly at `load()` before creating any handle or invoking mismatched natives. Non-goals: replacing `std_abi` or target checks, or changing the C header contract.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1476](https://github.com/kixel-ai/rust2/issues/1476)):

- ✅ Cover all three JS bindings emitted from `ffi/src/web.rs` (Node, Web, and React Native JSI) in one `m1` quest, since all three currently check only the C header contract and `std_abi` while Kotlin (`ffi/src/kotlin.rs:131-139`) and Python (`ffi/src/python.rs:267-272`) already hash their generated glue and runtime into a binding-specific contract (rejected: fixing only Node in `m3` and leaving Web and React Native JSI unchecked).

Implementation notes:

- Node (`ffi/src/node.rs`, `ffi/runtime/rt.node.ts`), Web (`ffi/src/web.rs`, `ffi/runtime/rt.ts`), and React Native JSI (`ffi/src/jsi.rs`, `ffi/runtime/rt.rn.ts`, `ffi/runtime/rt.jsi.hpp`) currently verify only `{prefix}_contract` (the C header contract), `{prefix}_std_abi`, and `{prefix}_target`. A change to the JS-to-native protocol that leaves the C header unchanged (such as [PR #1466](https://github.com/kixel-ai/rust2/pull/1466) adding a `free` argument to `$handle` and extending `FREES`) therefore passes `load()` and aborts or misbehaves on the first call.
- Compute a deterministic `StableHasher` glue contract per JS target over every generated and runtime wire-layout input, excluding host paths and timestamps so identical checkouts produce identical hashes:
  - Web: `src/web/mod.rs`, `ffi/runtime/web.rs` (including the ordered `#[repr(C)] pub struct Fns` slot layout beside `runtime::FNS`), `rt.ts`, and generated `glue.ts`.
  - Node: `src/node/mod.rs` (`CALLS`, `EXTERNS`, `FREES`), `rt.node.ts`, generated `glue.ts`, and the built-in N-API helper definitions registered by `rust2_std::node::register` (`ffi/runtime/std/node.rs:2528-2570`: `$init`, `$handle`, `$close`, `$base`, etc.). Have the addon report the Node wire protocol from the `rust2-std` crate it actually links (e.g., folded into or checked alongside the generated glue hash) so linking a different `rust2-std` build with changed built-in helpers cannot slip past `load()`.
  - React Native JSI: `cpp/<prefix>_jsi.cpp`, `ffi/runtime/rt.jsi.hpp`, and `rt.rn.ts`.
- Check the binding-specific glue contract at `load()` before creating any handle or running `$init`/runtime setup, in addition to the existing C header contract, `std_abi`, and target checks (preserving `{prefix}_contract` on Web `.wasm` so non-JS WASI hosts loading the C ABI module still match the C header). Report both builds on mismatch.
- Verify positive controls (identical/relocatable exports load cleanly and do not diverge across paths) and negative controls (mismatched glue contract values are rejected at `load()` without invoking mismatched native calls).

## Closes

- [#1476](https://github.com/kixel-ai/rust2/issues/1476)

## Related

- [Drop live handle-table Rust objects on Node environment teardown](/quest/m3/ffi-node-teardown-drops.md) - [PR #1466](https://github.com/kixel-ai/rust2/pull/1466) accepted this follow-up after changing `$handle` and `FREES` without changing the C header
