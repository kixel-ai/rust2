# [L] TypeScript: cross every bytes::Bytes as std.Bytes, inside values too

## Goal

In the TypeScript bindings (web and Node), a `bytes::Bytes` crosses as `@rust2/std`'s `std.Bytes` everywhere Rust gives one to JavaScript: a call's return, as today, and also a record's field, a list's item, and an enum variant's field, `Option<Bytes>` among them. A record's `Bytes` then lends Rust's buffer as a direct return does, instead of copying it into a `Uint8Array`, and passing it back gives Rust a second owner with no copy. `Vec<u8>` inside a value stays a `Uint8Array`, and a direct return of bytes keeps today's `std.Bytes`.

Non-goals: borrowed delivery views such as `Ref<Frame>.payload` as `ReadonlyBytes`, which follow from [ffi-refs](/quest/m1/ffi-refs/README.md) and [mut-containers](/quest/m1/ffi-rs/mut-containers.md); bytes Rust lends a JavaScript callback for one call, which it still copies; and the other bindings, which already lend.

## Plan

Decided 2026-12-12 (maintainer, from the advisor on [kixel-ai/rust2#1133](https://github.com/kixel-ai/rust2/pull/1133)):

- ✅ `Bytes` is `std.Bytes` in TypeScript in every position: returns, record fields, list items, and enum fields; `Vec<u8>` stays a `Uint8Array` (rejected: keeping the copy into a `Uint8Array`; a GC-only, non-disposable `Bytes`, as a second type or a mode flag). Why:
  - TypeScript is the outlier. A record's `Bytes` is copied today (`rt.bytes_` from `get` in `ffi/src/web.rs`, typed `Uint8Array` by `tt`), costing 97 µs at 1 MiB on Node 24 against a 0.2 µs lend ([Lending returned bytes](/bench/ffi/README.md#lending-returned-bytes)), while Python (`rt::bytes_out`'s `memoryview` over Rust's buffer), Swift (`Native.bytes`), Go (`std.Bytes`), and Kotlin (`Bytes.lent` past 1 KiB) already lend it inside a value and let the collector free it.
  - moq-net's `Frame` on moq's `main` is a plain record (`pub timestamp`, `pub payload: Bytes`, `pub created`), so every TypeScript frame read pays that copy.
  - A mutable `Uint8Array` matches `Vec<u8>`, not an immutable, reference-counted `Bytes`, so standing it in for `Bytes` breaks AGENTS.md's rule that a native type stands in only where it matches Rust.
- ✅ Keep `[Symbol.dispose]` on the one `std.Bytes` class. A record holding one needs no dispose: the collector frees an undisposed lend, and `rt.ts`'s `lends()` budget (a quarter of memory, a third of growth) already turns later returns into copies while lends pile up. A spread copy of a record shares its `std.Bytes`, so disposing it through either copy closes both, and a read after throws `Bytes is closed`.
- ✅ `std.Bytes.clone()` makes an independent owner: for lent bytes, a second Rust owner through `<prefix>_buf_clone` (a refcount bump, no byte copy), for copied bytes, a new `std.Bytes` over the same immutable copy; disposing one leaves the other readable. This adds a `clone` hook to `@rust2/std`'s `Lender`.
- ✅ A record, list, or enum passed to Rust passes this library's lent `std.Bytes` inside it with no byte copy, so a frame read and written back, alone or in a batch such as `&[Frame]`, passes its payload without one. Copied bytes and another library's are copied, as today.

Agent (minor): a caller builds a record's `Bytes` field from its own data with `std.bytes(data: Uint8Array): std.Bytes`, which copies it, as `std.str` makes a `std.Str`: AGENTS.md's explicit conversion into a runtime wrapper type, since `std.Bytes`'s constructor stays Rust's alone.

Implementation:

- `ffi/src/web.rs`: type `Type::Bytes` and `Option<Bytes>` as `std.Bytes` in `tt` (records, lists, enum fields, futures, and streams alike). Read it in `get` with `rt.returnedBytes` where owned, and where Rust lends it to a callback (`own` false) as a copy wrapped in a `std.Bytes`. `Type::Slice` and `Type::Vec` keep `Uint8Array` inside values. Update `returned`'s and `lends`'s docs, which say nothing inside another value lends.
- Writing nested `Bytes` to Rust, following where the C glue takes a buffer (`take`) or only reads it:
  - Where the glue takes it, as a field of a record or enum passed by value, as `&T` (the glue lifts a `&Record` parameter with `take` true and frees what it took), or as a `&mut self` receiver written back: `rt.putBytes` writes a view, and the call's `gives` adds that field's `rt.shared`, so the second owner is made only once nothing left to lower can throw (`rt.ts`'s `shared` contract).
  - Where the glue only reads it, as a list's items, `&[Frame]`'s included (`ffi/c/src/glue.rs` lifts them with `take` false): `rt.putBytes` writes this library's lent buffer with its owner, held for the call, and `rust2-std`'s `Buf::bytes_in` with `take` false shares an owned buffer through its owner (a refcount bump, as `buf_clone` makes) instead of copying it. `vec_in` still copies, as only a sole owner's allocation becomes a `Vec`. That `bytes_in` change reaches every binding, which then passes a `Bytes` it holds in a list with no copy.
  - A JavaScript closure's return keeps `rt.copiedBytes` for copied bytes and another library's, and gives Rust a `buf_clone` owner for this library's lent bytes, so Rust never takes a view of the closure's freed stack.
- `ffi/runtime/std.ts`: add `Bytes.clone()`, `std.bytes()`, and `Lender.clone`; `ffi/runtime/rt.ts` implements the lender's `clone` for web and Node.
- `ffi/README.md`'s TypeScript (web) section: replace "Bytes inside another value ... are copied into a `Uint8Array`" with the new rule, the spread-sharing, `clone()`, and `std.bytes()`.
- Benchmark (the open item from [kixel-ai/rust2#1133](https://github.com/kixel-ai/rust2/pull/1133)): add a record-field row to [bench/ffi](/bench/ffi/README.md)'s TypeScript cases timing a record's `Bytes` field from 16 B to 1 MiB, copy against lend, disposed and left undisposed in a read loop (where the collector holds lends, and `lends()`'s budget then turns returns into copies), on Node, Chromium, and Firefox, plus the Node-API addon, and set the lend-versus-copy threshold for bytes inside a value from its crossover: `LEND`'s 64 B if it matches, else a constant of its own, with the row's numbers explained in the README.
- Differential tests in the api fixture against native Rust's transcript, on web and Node: a record with a `Bytes` and an `Option<Bytes>` field, a `Vec<Bytes>`, and an enum variant holding `Bytes`, each returned, read, and passed back by value, as `&T`, in a `Vec`, and in a borrowed slice, with JavaScript's `std.Bytes` still readable after each call and Rust asserting the passed-back buffer's pointer is the one it returned (no copy) for lent sizes; a JavaScript closure returning a record with copied and lent `Bytes`; a spread copy disposed, then read through the other copy, throws `Bytes is closed`; a `clone()` stays readable after its original is disposed; `std.bytes()` round-trips. See each new check fail on a variant that copies.
- Update `ffi/moq/moq.ts`, `ffi/moq/bench/export.ts`, and `surface/` for `Frame.payload: std.Bytes`.
- Breaking for `@rust2/std` (web 0.2.0, unreleased ABI 2) and every generated TypeScript package: land it in place as a `feat(ffi)!:` change and ship it in the next release a maintainer cuts, bumping a version only where a check requires it.

## Waiting

- Maintainer: The shared extractor rejects a synchronous closure returning an ordinary record such as `Packet` before any binding runs (`nightly/extract/src/collect.rs`, `closure`). How should the TypeScript test cover the planned closure result?
  - Keep the TypeScript scope (Recommended) - test a JS closure returning the record through a promise and exercise the byte return writer inside a synchronous callback. This covers both ownership paths without expanding any other binding.
  - Support synchronous record returns across bindings - extend extraction and every backend's callback ownership rules in this work, including Kotlin's plain callback decoder, which currently handles only records without buffers.

## Related

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - adds `ReadonlyBytes` for borrowed bytes beside this owned `std.Bytes`
- [Cross a mutable container as a reusable handle](/quest/m1/ffi-rs/mut-containers.md) - owns `&mut Bytes` handles; its by-value rule yields to this quest for TypeScript `Bytes`
- [Split JS/TS FFI backends](/quest/m1/ffi-split/js-bindings.md) - moves `ffi/src/web.rs` and the runtimes this edits, without changing the generated surface
- [Align rust2-ts boundaries with @rust2/std](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md) - the shared boundary contract, where a `Bytes` is `std.Bytes` by this rule and `Uint8Array<ArrayBuffer>` stands for owned `Vec<u8>`
- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - types the transferable `Uint8Array<ArrayBuffer>` that `std.Bytes.slice()` returns
- [Frame delivery](/quest/m2/frame-delivery.md) - batch delivery of the `Frame` records whose payload this lends
