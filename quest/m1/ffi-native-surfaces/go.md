# [S] Go core concrete Ref/RefMut

## Goal

Wire concrete `Ref[T]` and `RefMut[T]` into `rust2-go` over `std_ref` (migrating Go off legacy `Object::lent`/`Lender` while keeping the `go 1.24` consumer floor and concrete arguments so value `Ref`s never escape to the heap behind an interface).

Non-goals: Go 1.23+ `iter.Seq2[Item, error]` lazy iterators and `With*` scoped helpers (split to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md)), introducing Go parameter interfaces that escape `Ref` values to the heap, or synthesizing `collect()`.

## Plan

Decided 2026-12-04, 2026-12-10, and amended 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ use concrete tagged arguments for eligible views and keep Go's other concrete `Ref[T]`/`RefMut[T]` parameters off the heap in `m1` without waiting on [iterators.md](/quest/m1/ffi-refs/iterators.md), moving `iter.Seq2[Item, error]` and `With*` scoped helpers to [kotlin-go-ergonomics](/quest/m2/ffi-ergonomics/kotlin-go-ergonomics.md) (rejected: Go parameter interfaces; bundling with C#).

- Wire `Ref[T]` and `RefMut[T]` over `std_ref` in `rust2-go` (migrating Go off legacy `Object::lent`/`Lender`, replacing implicit `.clone()` on borrowed returns, copying only sized `Copy + 'static` types automatically, returning `&str`/`&[u8]`/`&[T]` as strict `Ref` with explicit copy, keeping concrete `Ref[T]`/`RefMut[T]` parameters via `.AsRef()`/`.AsMut()` for owned handles, escaping shared `&Vec<T>`/`&[u8]`/`&[T]`/`&Bytes`, and non-container `&mut` values — with non-escaping sync `&T` value parameters following [the call-scoped view rule](/bench/ffi/views.md#parameter-rule) — and leaving `&mut Vec`/`String`/`Bytes`/`BytesMut`/`Box<[u8]>` handles to [mut-containers](/quest/m1/ffi-rs/mut-containers.md)).
- Update Go surface snapshots, `ffi/README.md`, and differential tests.

The view arm of each generated anonymous union is opaque bytes to cgo. Go code
must pin or copy its own memory before passing a view and keep it stable for the
call. If typed arguments are useful, the Go migration can generate a per-function
`static inline` wrapper in its own cgo preamble during the same crossing. This
does not change the C ABI or add a shared C helper.
