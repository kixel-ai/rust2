# [S] Go core concrete Ref/RefMut

## Goal

Wire concrete `Ref[T]` and `RefMut[T]` into `rust2-go` over `std_ref` (migrating Go off legacy `Object::lent`/`Lender` while keeping the `go 1.24` consumer floor and concrete `.AsRef()`/`.AsMut()` parameters so value `Ref`s never escape to the heap behind an interface).

Non-goals: Go 1.23+ `iter.Seq2[Item, error]` lazy iterators and `With*` scoped helpers (split to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md)), introducing Go parameter interfaces that escape `Ref` values to the heap, or synthesizing `collect()`.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ keep Go's concrete `Ref[T]`/`RefMut[T]` parameters off the heap in `m1` without waiting on [iterators.md](/quest/m1/ffi-refs/iterators.md), moving `iter.Seq2[Item, error]` and `With*` scoped helpers to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md) (rejected: Go parameter interfaces; bundling with C#).

- Wire `Ref[T]` and `RefMut[T]` over `std_ref` in `rust2-go` (migrating Go off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy, keeping concrete `Ref[T]`/`RefMut[T]` parameters via `.AsRef()`/`.AsMut()` for owned handles, escaping shared `&Vec<T>`/`&[u8]`/`&[T]`/`&Bytes`, and non-container `&mut` values — with non-escaping sync `&T` value parameters following [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md) — and leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md)).
- Update Go surface snapshots, `ffi/README.md`, and differential tests.

## Required

- [values](/quest/m1/ffi-refs/values.md) - provides the value-node `.as_ref()`/`.as_mut()` runtime its shared value parameters take
- [non-escaping-spike](/quest/m1/ffi-refs/non-escaping-spike.md) - settles whether non-escaping sync `&T` value parameters use call-scoped views or value-node `.as_ref()` before Go locks its surface
- [reserve-commit](/quest/m1/ffi-refs/reserve-commit.md) - provides the consuming conversion of a value holding handles
- [non-send](/quest/m1/ffi-refs/non-send.md) - gives a borrow of a non-`Send` object a `std_ref` form, so its legacy lent handle has none left to keep
