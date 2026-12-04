# [XL] Cut rust2-ts CPU micro-opt, raw-pointer, and copy-fixpoint passes for a simple internal value/box model

## Goal

Delete the ~16k LOC of CPU micro-optimization passes (`mir/fuse.rs`, `mir/scalar.rs`, `mir/encode.rs`, `mir/inline.rs`) and raw-pointer/unsafe/copy-fixpoint analyses (`pointer.rs`, `mir/holders.rs`, `mir/decided.rs`, `mir/origin.rs`, `mir/mirror.rs`, `copy.rs`, `mir/alloc.rs`, `unions.rs`, `mir/memory.rs`, `array_slice.rs`, `alloc.rs`), replacing them with a uniform internal safe-Rust lowering (in-place mutation for `!Copy` structs/collections, value copies `{ ...x }` for `Copy` structs, `{ v }` boxes for `&mut` primitives/enums) that refuses raw pointers, unions, and `std::alloc` loudly at their spans and eliminates the `out$` `Uint8Array` memory retention leak and broken non-root calling conventions.

Non-goals: pruning exotic `std` collections/runtime modules or wiring `@rust2/std` boundary `Ref<T>`/`RefMut<T>` (owned by [prune-std-and-boundary-ref](/quest/m2/ts-simplify/prune-std-and-boundary-ref.md)).

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ delete the WASM-chasing optimizer passes and raw-pointer whack-a-mole in favor of a simple, fast internal value/box model relying on `rustc`'s borrow checker for internal safe Rust (rejected: keeping existing optimizer/pointer passes).

- **Delete optimizer passes (`~6.3k LOC`):** remove `mir/fuse.rs`, `mir/scalar.rs`, `mir/encode.rs`, and `mir/inline.rs`. Removing `mir/scalar.rs` also eliminates the module-global `out$` return-slot leak (`out$ref_slice_u8.pData` permanently retaining `Uint8Array`/`ArrayBuffer` instances) and ensures every exported function uses a normal JS calling convention.
- **Delete raw-pointer/unsafe/aliasing machinery (`~9.5k LOC`):** remove `pointer.rs`, `mir/holders.rs`, `mir/decided.rs`, `mir/origin.rs`, `mir/mirror.rs`, `copy.rs`, `mir/alloc.rs`, `unions.rs`, `mir/memory.rs`, `array_slice.rs`, and `alloc.rs`, plus the corresponding `WeakMap` (`ERASED`, `LONE`, `RAW_ARCS`, `RAW_RCS`) and `Proxy` machinery in `ts/runtime/rs.ts`. Refuse raw pointers (`*const`/`*mut`/`NonNull`), `union`, and `std::alloc` loudly at their spans (preserving the safe-Rust forcing function).
- **Simple internal lowering:**
  - `!Copy` structs and collections: mutate JS objects directly in place (zero wrapper, sound because `rustc` guarantees no aliasing `&mut`).
  - `Copy` structs/enums/tuples: copy by value (`{ ...x }`) on copy/move (zero `copy.rs` whole-program fixpoint re-lowering loop).
  - `&mut` of JS primitives/enums/immutable values: wrap address-taken locals in a monomorphic 1-field box `{ v: T }` instead of closure-allocating `rs.place(() => x, v => x = v)`.
- Update `ts/README.md`, `ts/fixtures/reject/expected.txt`, and `ts/fixtures/lang/*` (removing fixtures that only tested raw-pointer/union/alloc/out-slot behavior) and verify differential parity against native Rust on all remaining safe-Rust, `bindgen`, `task`, `tokio`, `codec`, and `model` fixtures.
