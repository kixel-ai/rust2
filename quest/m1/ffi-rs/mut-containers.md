# [L] Cross a mutable container as a reusable rs.Vec, rs.String, or rs.Bytes handle

## Goal

rust2-ffi exports a `&mut` of a `Vec<T>`, `String`, `Bytes`, `BytesMut`, or `Box<[u8]>`, and a
`&mut [T]` borrowing one, in every position (a sync call, an `async fn` or `Poll`, an
`Option<&mut>`, a callback, and a returned borrow tied to it) and in every binding, as a
runtime handle the caller makes once and reuses, instead of copying it in and writing it
back or refusing it. moq-net's `read_batch(&mut Vec<(Timestamp, Bytes, Instant)>, max)` and
moq's eight `&mut` byte-buffer cursors export through it, and Rust's semantics hold: the
call or future borrows the handle exclusively, keeps its capacity, and leaves what it changed,
a cancelled future's partial changes included.

## Plan

The [rs.* spike](/bench/ffi/rs.md) measured a handle against today's copy and writeback in
every `just ffi bench` binding: a fill of 100 items costs 1.4 to 7 times less as one handle
call in every managed binding, and 6 to 7 ns more in C and C++; reading the contents costs
a native list's price only through one bulk copy, while a call per element costs 10 to 280
ns; and per-`T` glue costs about 15 KiB a library, for the two element types moq needs.

Recommended by the spike, pending the picks below:

- `&mut` of a container is `rs.Vec<T>` (and `rs.String`, `rs.Bytes`) in every position, with
  `len`, `get`, `set`, `push`, `clear`, `to_vec`/`toNative`, `copy_into`, and `extend`; a
  container taken by value or returned stays the language's own, as today.
- Minimal per-`T` exports, emitted only for each `T` some export takes `&mut`; a type-erased
  element vtable only once an export's instances pass [codegen size](/quest/m1/ffi-size/codegen-size.md)'s budget.
- No record holds an `rs.*` handle, so no record needs disposal.
- Differential tests against native Rust in the api fixture: a future that pends after
  changing the value, then completes or is dropped; capacity kept across calls; a `&mut [T]`
  write visible in the vector.
- Replaces [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)'s
  `quest/m2/future-mut-value.md`: retire it when either lands.

## Audit

- deps

## Waiting

- Maintainer: Should C and C++ also take a `&mut` container as an `rs.Vec` handle in a sync call? Their writeback costs 6 to 7 ns less than the handle's checked borrow (bench/ffi/rs.md): for bytes it transfers the owned buffer Rust returned and Rust reuses its allocation, so nothing is copied, and 100 words copy in and out. Every managed binding gains 1.4 to 7 times from the handle.
  - Handle in every binding (Recommended) - one ABI rule, and the same handle a future needs, for 7 ns a call in C
  - Keep C and C++'s writeback in sync calls - saves C 7 ns a call, at two ABIs for one Rust type
- Maintainer: Should a container a function returns, or takes by value, stay the language's own list, string, or bytes, or also cross as an `rs.*` handle so a value passed from one Rust call to the next skips its copies? A `BTreeMap` rebuild costs 2 to 50 times Rust's own work, a `Vec<u32>` 2 to 10 times, and moq has two streaming frame-vector paths, one vector a chunk or fetched group: a video codec's `Split::decode` returns a `Vec<mux::container::Frame>` its `Import::decode` takes (AV1, H.264, H.265, as moq's CLI chains them), and `fmp4::Muxer::read` returns one a fetched group's `Muxer::fragment` takes as a `&[Frame]`. A binding caller lifts and lowers every frame's record and copies its payload where the binding copies bytes, three times for a short one in Dart; both paths are untimed. moq's other pass-throughs run once at setup, such as `Versions::alpns` into `Listener::with_protocols`.
  - Stay native (Recommended) - every read at a native list's speed and records stay eager; moq's frame paths pay their copies until timed, and a Rust-side split-and-import or read-and-fragment in moq would skip them without a second ABI
  - Also accept an `rs.Vec` where Rust takes `Vec<T>` by value or `&[T]`, and return one where asked - pass-through without a copy, at a second signature per parameter; a `&[T]` borrows the handle shared under the same checked borrow a `&Vec<T>` takes, and a by-value `Vec<T>` takes its contents, leaving it empty
  - Return `rs.*` handles too - pass-through everywhere, but each read pays a handle's creation, 1.5 to 5 times at 10 elements

## Related

- [Frame delivery](/quest/m2/frame-delivery.md) - `read_batch` waits on this
- [Spike shared rs runtime](/quest/m1/ffi-rs/multi-package-spike.md) - where the `rs.*` types live
- [Shrink generated glue](/quest/m1/ffi-size/codegen-size.md) - the glue budget per-`T` exports spend
