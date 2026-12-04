# [XL] Export borrowed references as runtime-checked Ref and RefMut across bindings

## Goal

`rust2-ffi` exports `&T` and `&mut T` across `rust2-std` and every binding as explicit runtime-checked `Ref<T>` and `RefMut<T>` wrappers (with automatic copying only for proven-equivalent `Copy` types and explicit `.clone()` otherwise), removing implicit cloning on borrowed returns and unblocking `&NonClone`, `&mut T` returns, and multi-argument borrows before `moq` locks v1.

## Plan

Implement the design settled by the [Ref and iterator spike](/quest/m1/ffi-refs/spike.md):

- Add generalized epoch-checked `Ref<T>` and `RefMut<T>` support (including multi-lender chains and NLL invalidation for `RefMut<T>`) to `rust2-std` and the per-language `std` packages.
- Replace implicit `.clone()` on borrowed returns and the ad-hoc `Object::lent` disguise with explicit `Ref<T>` / `RefMut<T>` types, requiring `Ref<T>` / `RefMut<T>` in parameters as settled by the spike while keeping `Copy` optimizations where proven equivalent.
- Reconcile any overlap with [mut-containers](/quest/m1/ffi-rs/mut-containers.md) and update `ffi/README.md`, `ffi/FACADE.md`, and generated binding surfaces.
- Prove borrow exclusivity, epoch invalidation (`Outlived`), drop order, multi-lender lifetimes, and explicit `.clone()` differentially against native Rust in `ffi/fixtures/api` across every binding.

## Required

- [Ref and iterator spike](/quest/m1/ffi-refs/spike.md) - settles the `Ref<T>` / `RefMut<T>` ABI, `Copy` threshold, and per-language surface
- [Per-language std packages](/quest/m1/ffi-rs/std-packages/README.md) - where shared `std.Ref` and `std.RefMut` runtime wrappers live
