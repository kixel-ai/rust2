# [XL] Export borrowed references as runtime-checked Ref and RefMut across bindings

## Goal

`rust2-ffi` exports `&T` and `&mut T` across `rust2-std` and every binding as explicit runtime-checked `Ref<T>` and `RefMut<T>` wrappers (with automatic copying only for proven-equivalent `Copy` types and explicit `.clone()` otherwise), removing implicit cloning on borrowed returns and unblocking `&NonClone`, `&mut T` returns, and multi-argument borrows before `moq` locks v1.

## Plan

Implement the design the [Ref and iterator spike](/bench/ffi/refs.md) settled:

- Add generalized epoch-checked `Ref<T>` and `RefMut<T>` support (including multi-lender chains and NLL invalidation for `RefMut<T>`) to `rust2-std` and the per-language `std` packages, as plain values over type-stable lender nodes with node reclamation, a three-word `Ref`, and owned handles' borrow state moved into nodes.
- Replace `Object::lent`, `Lender`, and `Object::lender_local` outright with nodes, leaving no parallel lending path, and add a `#[repr(C)]` three-word `std_ref` that every borrowed C parameter and receiver takes (an owned handle passes a null lender via `<T>_as_ref`), bumping rust2-std's ABI number and minor version as `ffi/tests/abi.rs` requires.
- Replace implicit `.clone()` on borrowed returns with explicit `Ref<T>` / `RefMut<T>` types, requiring `Ref<T>` / `RefMut<T>` in parameters as settled by the spike while copying only sized `Copy` types automatically.
- Return `&str`, `&[u8]`, and `&[T]` (even of a `Copy` `T`) as strict `Ref<str>` / `Ref<[u8]>` / `Ref<[T]>` that callers copy explicitly with `.to_string()` / `.to_vec()`, changing every text and slice getter (such as moq's `Path::as_str`) in every binding and the `&str`, `&[u8]`, and `&[T]` rows of `ffi/README.md`.
- Reconcile any overlap with [mut-containers](/quest/m1/ffi-rs/mut-containers.md) and update `ffi/README.md`, `ffi/FACADE.md`, and generated binding surfaces.
- Prove borrow exclusivity, epoch invalidation (`Outlived`), drop order, multi-lender lifetimes, and explicit `.clone()` differentially against native Rust in `ffi/fixtures/api` across every binding.

## Required

- [Per-language std packages](/quest/m1/ffi-rs/std-packages/README.md) - where shared `std.Ref` and `std.RefMut` runtime wrappers live
