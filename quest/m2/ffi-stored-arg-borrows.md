# [L] Support borrows stored into argument containers and lifetime-bearing objects

## Goal

Apply Rust's region constraints to argument types that store borrows — such as `&mut Vec<&'a T>` and `Slot<'a>::set(&self, &'a T)` — tracking lender dependencies across mutation, transfer, replacement, errors, and cancellation without holding unrelated roots indefinitely, and lifting the source-spanned refusals left in place by [mut-containers](/quest/m1/ffi-rs/mut-containers.md).

## Plan

Split out of [mut-containers](/quest/m1/ffi-rs/mut-containers.md) by the maintainer's 2026-12-15 decision (`/quest-back` + pre-start `quest advise`): neither `moq` use case needs dynamic stored-borrow lifetime tracking, and simply accumulating lenders on `Object<T>` can retain unrelated roots indefinitely.

- Preserve the settled soundness invariant from [PR #1717](https://github.com/kixel-ai/rust2/pull/1717#issuecomment-7674029534): record the lenders a stored borrow adds to the argument holding it, and hold them before the call releases its locks.
- Model mutable lender-set updates for lifetime-bearing handles (`Slot<'a>::set(&self, &'a T)`) and `&mut Vec<&'a T>` containers across mutation, transfer between containers, element replacement, error paths, and cancelled futures.
- Keep source-spanned refusals until each case is proven sound with differential tests against native Rust.

## Waiting

- Maintainer: Wait for a concrete exported consumer (such as `moq` or `kixel-ai/code`) that requires storing a borrow into an argument container (`&mut Vec<&'a T>`) or lifetime-bearing object (`Slot<'a>::set(&self, &'a T)`), matching [private-field-value](/quest/m2/private-field-value.md); until then both forms remain refused with source spans.

## Required

- [Cross a mutable container as a reusable handle](/quest/m1/ffi-rs/mut-containers.md) - lands the reusable `std.Vec` / `std.String` / `std.BytesMut` handles (both halves wait here together on purpose until a concrete consumer appears)
