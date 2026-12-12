# [S] Go Ref/RefMut, iter.Seq2 lazy iterators, and scoped With* helpers

## Goal

Wire concrete `Ref[T]` and `RefMut[T]` into `rust2-go` (keeping the `go 1.24` consumer floor and concrete `.AsRef()`/`.AsMut()` parameters so value `Ref`s never escape to the heap behind an interface), expose Go 1.23+ `iter.Seq2[Item, error]` on synchronous lazy iterators beside `Next()`/`Close()`, and add scoped `With*` helpers for resource-holding borrows.

Non-goals: introducing Go parameter interfaces that escape `Ref` values to the heap, dropping manual `Next()`/`Close()` stepping, or synthesizing `collect()`.

## Plan

Decided 2026-12-04 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ keep Go's concrete `Ref[T]`/`RefMut[T]` parameters off the heap and add `iter.Seq2[Item, error]` + `With*` helpers directly in the split `rust2-go` crate, split from C# (rejected: Go parameter interfaces; bundling with C#).

- Wire `Ref[T]` and `RefMut[T]` over `std_ref` in `rust2-go` (migrating Go off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy, keeping concrete `Ref[T]`/`RefMut[T]` parameters via `.AsRef()`/`.AsMut()` including shared `&Vec<T>`/`&[u8]`/`&[T]`/`&Bytes`, and leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md)).
- Expose Go 1.23+ `iter.Seq2[Item, error]` on synchronous lazy iterators: call `Next()` lazily per iteration, yield any `Outlived` or `ErrClosed` check error as the final pair (matching `All(ctx)` streams and Go's error rule), run `defer it.Close()` immediately on `break`, `return`, or `panic`, preserve non-lending item lifetimes for `Ref[Item]` tied to root lenders, and keep `Next()`/`Close()` for manual stepping and lockstep iteration.
- Add scoped `With*` helpers (`func(r Ref[T]) error`) for borrowing structs with drop glue (guards) and value-node loans so callers cannot forget `defer Close()`.
- Update Go surface snapshots, `ffi/README.md`, and differential tests (including `iter.Seq2` early `break`/panic cleanup and mid-loop lender-close `ErrClosed`/`Outlived` error tests).

## Required

- [Core std_ref ABI and C references](/quest/m1/ffi-refs/references.md) - provides the `std_ref` ABI, extractor region rules, and C runtime
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides lazy borrowing iterators wrapped by `iter.Seq2`
- [Split C-ABI backends into stable rust2-cpp, rust2-swift, and rust2-go](/quest/m1/ffi-split/cpp-swift-go.md) - provides the standalone `rust2-go` crate
