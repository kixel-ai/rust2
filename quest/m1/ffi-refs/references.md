# [M] Core std_ref ABI, extractor region rules, and C Ref/RefMut bindings

## Goal

Finish the `rust2-std` C ABI (`std_ref` in `ffi/runtime/std.h`, removing legacy `Object::lent`/`Lender`/`Object::lender_local`), implement rustc region-constraint extraction in `ffi/extract` (settling the two open soundness questions below), and wire runtime-checked `Ref`/`RefMut` into `rust2-c` / the C backend with differential C tests, providing the settled core that each split per-language crate wires directly in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md).

Non-goals: implementing throwaway strict `.as_ref()`/`.as_mut()` on owned object handles across the other 7 language backends (each split crate wires `Ref`/`RefMut` directly with its native surface), building parallel value-node handles for `&mut Vec`/`String`/`Bytes` (owned by [mut-containers](/quest/m1/ffi-rs/mut-containers.md)), or `#1530` (split to [mut-self-values](/quest/m1/ffi-refs/mut-self-values.md)).

## Plan

Decided 2026-12-07 (maintainer, `/quest-run`): start without waiting on std package registry publishes.
Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ narrow this quest (and active draft [PR #1515](https://github.com/kixel-ai/rust2/pull/1515)) to the core `std_ref` ABI, extractor region rules, and C backend so [ffi-split](/quest/m1/ffi-split/README.md) lands ahead of per-language `Ref`/`RefMut` wiring and each language lands its final [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md) owned-handle parameter design once; spin `#1530` out to [mut-self-values](/quest/m1/ffi-refs/mut-self-values.md); and let [mut-containers](/quest/m1/ffi-rs/mut-containers.md) own `&mut Vec`/`String`/`Bytes` handles (rejected: monolithic 8-language PR #1515 before `ffi-split`; baseline `.as_ref()` on owned handles before `ffi-native-surfaces`).

Already landed on `main` in [PR #1520](https://github.com/kixel-ai/rust2/pull/1520) and [PR #1527](https://github.com/kixel-ai/rust2/pull/1527):
- `ffi/runtime/std/lend.rs` and `ffi/runtime/std/refs.rs` (type-stable lender nodes, 51-bit epoch beside `LENT_MUT | EXCL | ONE | USERS`, join-node reclamation, loom tests in `ffi/tests/{refs,lend,reclaim}.rs`), and the ABI 2 (`0.2.0` / Go `2.0.0`) bump in `ffi/runtime/std/Cargo.toml`, `abi.txt`, and `ffi/release/std.json`.

Remaining work in this quest:
- Delete `Object::lent`, `Lender`, and `Object::lender_local` from `ffi/runtime/std/lib.rs`, leaving no parallel lending path, and expose the four-word `#[repr(C)]` `std_ref` (`const void *ptr`, `size_t len`, `void *node`, `uint64_t epoch_and_kind`, 24 bytes on wasm32 and 32 on 64-bit targets) in `ffi/runtime/std.h`.
- Give `std.Str` a lender node like any owned handle so returned borrows of `&str` parameters fail with `Outlived` after release, and route `!Sync` referents to per-thread home nodes through `_homed` dispatch.
- Implement rustc region-constraint extraction in `ffi/extract` and IR representation in `ffi/ir`, copying only sized `Copy + 'static` types automatically (a `Copy` type holding a borrow stays a `Ref`), keeping strict value-node `.as_ref()`/`.as_mut()` for non-container values (`record`, `Copy` scalars) and `std.Str` (leaving `&mut Vec`/`String`/`Bytes` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md)), and returning `&str`, `&[u8]`, and `&[T]` as strict `Ref`s.
- Emit `std_ref` parameters, returns, and receiver auto-ref in the C glue and C backend (`ffi/src/glue.rs`, `ffi/src/c.rs`, or `rust2-c` once [c-and-c-bindings](/quest/m1/ffi-split/c-and-c-bindings.md) lands), keeping non-C backends compiling until each split crate wires its own `Ref`/`RefMut` surface in [ffi-native-surfaces](/quest/m1/ffi-native-surfaces/README.md).
- Prove borrow exclusivity, epoch invalidation (`Outlived`), drop order, multi-lender lifetimes, and explicit `.clone()` differentially against native Rust in `ffi/fixtures/api` for C.

Open questions the spike left for this quest to settle against real code and differential tests ([PR #1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7423749205)):
- A borrow stored into an existing argument (`fn replace<'a>(dst: &mut Vec<&'a Entry>, src: &'a Entry)` or `Slot<'a>::set(&self, src: &'a Entry)` over `Cell`) adds no lender under the return-lifetime rule alone: apply rustc's region constraints to lifetimes inside every argument's type as well as the return's, recording new lenders and retaining needed holds before releasing locks.
- Consuming conversion of a list or record holding handles when one handle fails its check (such as a live handle followed by a moved one): use the runtime's reserve-then-commit pattern (`ffi/runtime/std/lib.rs`), checking every handle before moving any so a failure leaves live handles usable.
