# [XL] Export borrowed references as runtime-checked Ref and RefMut across bindings

## Goal

`rust2-ffi` exports `&T` and `&mut T` across `rust2-std` and every binding as explicit runtime-checked `Ref<T>` and `RefMut<T>` wrappers (with automatic copying only for proven-equivalent `Copy` types and explicit `.clone()` otherwise), removing implicit cloning on borrowed returns and unblocking `&NonClone`, `&mut T` returns, and multi-argument borrows before `moq` locks v1.

## Plan

Implement the design the [Ref and iterator spike](/bench/ffi/refs.md) settled:

- Add generalized epoch-checked `Ref<T>` and `RefMut<T>` support (including multi-lender chains and NLL invalidation for `RefMut<T>`) to `rust2-std` and the per-language `std` packages, as plain values over type-stable lender nodes whose one 63-bit epoch is bumped on every invalidation and on node reuse, with join nodes reclaimed under atomic ownership or a refcount, and owned handles' borrow state moved into nodes; a loom model beside `ffi/tests/borrow.rs` covers reclamation and a borrowing struct's handoff.
- Replace `Object::lent`, `Lender`, and `Object::lender_local` outright with nodes, leaving no parallel lending path, and add one four-field `#[repr(C)]` `std_ref` (`const void *ptr`, `size_t len`, `void *node`, `uint64_t epoch_and_kind`, so 24 bytes on wasm32 and 32 on 64-bit targets) that every borrowed C parameter and receiver takes (an owned handle passes a null lender via `<T>_as_ref`, while `std.Str` gets a node like any owned handle, so a returned borrow of a `&str` parameter names it and fails with `Outlived` after release), bumping rust2-std's ABI number and minor version as `ffi/tests/abi.rs` requires.
- Keep a `Ref` of a `!Sync` referent on the thread that made it, recorded in a node of its own, through `_homed` dispatch, since two lenders' locks cannot guard one aliased referent; a borrow with no lender reuses one home node per thread, invalidated when that thread exits.
- Replace implicit `.clone()` on borrowed returns with explicit `Ref<T>` / `RefMut<T>` types, copying only sized `Copy + 'static` types automatically (a `Copy` type holding a borrow is a `Ref`) and documenting address identity as that copy's one observable difference.
- Make `&T` parameters take strictly `Ref<T>` and `&mut T` parameters `RefMut<T>` in every binding (one `std_ref` type in C), passed with `.as_ref()` / `.as_mut()` on an owned object, `RefMut<T>.as_ref()` for a reborrow keeping its lender and epoch, and `std.Str.as_ref()` for `&str`; a record, bytes, or a list (and a `&mut` of a `Copy + 'static` value) converts with `.as_ref()` / `.as_mut()`, copying the native value once into a Rust-owned value with a node that the caller frees (close or finalizer), reusable across calls, with no implicit write-back (the caller reads a mutated value back explicitly), and a returned `Ref` passes on with no copy; a list or record holding object handles converts instead by an explicit consuming conversion that moves each handle in (a moved handle then fails with `MOVED`), and a list of `Ref<T>` converted into a `Vec<&T>` names the union of its elements' lenders as a borrowing struct; with no unions, interfaces, overloads, or implicit conversions, while an owned `T`, `Ref<T>`, and `RefMut<T>` each expose `T`'s receiver methods directly (auto-ref).
- Return `&str`, `&[u8]`, and `&[T]` (even of a `Copy` `T`) as strict `Ref<str>` / `Ref<[u8]>` / `Ref<[T]>` that callers copy explicitly with `.to_string()` / `.to_vec()`, changing every text and slice getter (such as moq's `Path::as_str`) in every binding and the `&str`, `&[u8]`, and `&[T]` rows of `ffi/README.md`.
- Reconcile any overlap with [mut-containers](/quest/m1/ffi-rs/mut-containers.md) and update `ffi/README.md`, `ffi/FACADE.md`, and generated binding surfaces.
- Prove borrow exclusivity, epoch invalidation (`Outlived`), drop order, multi-lender lifetimes, and explicit `.clone()` differentially against native Rust in `ffi/fixtures/api` across every binding.

Open questions the spike left for this quest to settle against real code and differential tests (the spike's closing rule, [kixel-ai/rust2#1322](https://github.com/kixel-ai/rust2/pull/1322#issuecomment-7423749205)):

- A borrow a call stores into an existing argument, as `fn replace<'a>(dst: &mut Vec<&'a Entry>, src: &'a Entry)` does, adds no lender under the return-lifetime rule, so `src`'s lender could close while `dst` still passes its checks. The likely answer applies rustc's region constraints to lifetimes inside each `&mut` argument as to the return's, adding the stored borrow's lenders to that argument's lender set (and holds) before the call releases its locks.
- What a consuming conversion of a list or record holding handles leaves when one handle fails its check, such as a live handle followed by a moved one: likely the runtime's reserve-then-commit pattern (`ffi/runtime/std/lib.rs`), checking every handle before moving any, so a failure leaves the live handles usable.

## Required

- [Per-language std packages](/quest/m1/ffi-rs/std-packages/README.md) - where shared `std.Ref` and `std.RefMut` runtime wrappers live
