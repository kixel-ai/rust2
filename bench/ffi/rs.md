# rs.* std wrappers

What a handle-backed `rs.*` standard-library type would cost or save against today's
copied values, in every binding [`just ffi bench`](README.md) runs, and the ABI and type
rules that follow. Measured 2026-11-29 on **desktop**, an Intel Core Ultra 7 270K Plus (24
threads), at rust2 `00889f4d`, moq `1aa86d5e6`, 3 rounds of each program at a 1-minute load
average of 13 to 37 (median per program 13 to 37), so read the tables for ratios rather than
absolute cost; the instruction counts below do not depend on load. Rust 1.98.1, CPython
3.14.10, OpenJDK 21.0.13 with Kotlin 2.4.21, Swift 6.4, Go 1.27.3, Dart 3.14.0, .NET 10.0.404,
Node 24.22.2.

## Method

No `rs.*` type exists yet, so the prototype stands one in with what the exporter already
generates: a newtype object per container (`VecU8(Vec<u8>)`, `VecU32(Vec<u32>)`,
`MapU32(BTreeMap<u32, u32>)`, and `Batch(Vec<(Timestamp, Bytes, Instant)>)`), with `len`,
`get`, a bulk `to_vec`, and free functions taking it as `&mut` or by value. Each is a checked
handle, as a real `rs.Vec<T>` would be: every call borrows it through the C ABI's
compare-and-swap and takes a `status`. Beside each, the same function on today's copied
value: a `&mut Vec<T>` copied in and written back, a returned `Vec<T>` lifted into the
language's list, a `BTreeMap` crossing as a list of pairs Rust rebuilds. The
prototype is a `moq_net::spike` module patched into the stand-in, and an `rs:*` case group
in each of `ffi/moq/bench/export.*`, built by `just ffi bench-build` and run by its
`bench-program`s; [kixel-ai/rust2#1121](https://github.com/kixel-ai/rust2/pull/1121)'s first
commit, `b3fce336`, holds the patch, the programs, the scripts, and the raw rounds.

Cases, each a median over 3 rounds, wall ns per operation:

- **fill**: `fill(out: &mut Vec<T>, 100)` clears a buffer the caller reuses and pushes 100
  items, then the caller reads its first: copied in and written back today, or one handle
  call plus a `get(0)`, or plus a bulk `to_vec()`.
- **iteration**: Rust makes N `u32`s and the language sums them, per element: a returned
  list, a handle read a `get(i)` per element, or a handle copied out by `to_vec()`.
- **pass-through**: `a() -> b(&mut) -> c(owned)` entirely in Rust, per element, the value
  crossing back to the language between calls today and staying in Rust as a handle.
- **batch**: an `async` read of 32 ready 100 B frames, per frame, each frame's timestamp and
  payload taken: moq-net's `read_batch(&mut Vec<(Timestamp, Bytes, Instant)>, max)`
  ([frame delivery](/quest/m2/frame-delivery.md)) as a reused handle, against the
  owned-return `read_batch(max) -> Vec<...>` the exporter takes today.

## Results

Rust's column is its own types, a `Vec` reused where the bindings reuse one. Chromium and
Firefox run the wasm32 stand-in, as Node's first column does.

### Fill of 100 items into a reused buffer (ns per call)

| case | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart | C# | Node (wasm) | Node-API | Chromium | Firefox | Hermes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `&mut Vec<u8>` copied in, written back | 3.0 | 17 | 16 | 148 | 215 | 92 | 146 | 83 | 74 | 451 | 678 | 551 | 357 | 514 |
| handle, then `get(0)` | 3.0 | 23 | 23 | 54 | 157 | 22 | 80 | 61 | 49 | 96 | 87 | 78 | 114 | 381 |
| handle, then `to_vec()` | 3.0 | 28 | 30 | 93 | 223 | 85 | 155 | 92 | 76 | 206 | 296 | 235 | 272 | 796 |
| `&mut Vec<u32>` copied in, written back | 5.4 | 15 | 25 | 207 | 299 | 89 | 212 | 118 | 71 | 656 | 886 | 627 | 587 | 564 |
| handle, then `get(0)` | 5.4 | 24 | 24 | 54 | 159 | 23 | 81 | 63 | 52 | 85 | 73 | 77 | 115 | 384 |
| handle, then `to_vec()` | 5.4 | 31 | 44 | 127 | 313 | 46 | 197 | 114 | 90 | 780 | 817 | 599 | 374 | 683 |

### Iteration over N words Rust made (ns per element)

| case | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart | C# | Node (wasm) | Node-API | Chromium | Firefox | Hermes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| N=10, returned list | 0.51 | 0.82 | 1.4 | 5.2 | 28 | 2.2 | 6.8 | 4.5 | 3.4 | 29 | 42 | 84 | 25 | 92 |
| N=10, handle `get(i)` | 0.51 | 17 | 14 | 35 | 99 | 14 | 55 | 38 | 31 | 53 | 48 | 45 | 75 | 279 |
| N=10, handle `to_vec()` | 0.51 | 4.6 | 5.1 | 13 | 43 | 5.9 | 22 | 15 | 12 | 134 | 64 | 64 | 48 | 187 |
| N=100, returned list | 0.13 | 0.29 | 0.42 | 0.96 | 5.1 | 0.45 | 1.6 | 1.0 | 3.9 | 6.8 | 7.9 | 11 | 5.0 | 56 |
| N=100, handle `get(i)` | 0.13 | 12 | 11 | 26 | 76 | 10 | 41 | 27 | 21 | 39 | 38 | 34 | 55 | 205 |
| N=100, handle `to_vec()` | 0.13 | 0.65 | 0.78 | 1.8 | 6.4 | 0.84 | 2.9 | 2.4 | 2.5 | 9.1 | 9.3 | 10 | 6.8 | 68 |
| N=10,000, returned list | 0.09 | 0.22 | 0.30 | 0.59 | 5.7 | 0.30 | 0.96 | 0.59 | 1.6 | 4.1 | 6.3 | 5.3 | 1.9 | 52 |
| N=10,000, handle `get(i)` | 0.09 | 11 | 10 | 25 | 79 | 10 | 38 | 26 | 20 | 37 | 33 | 31 | 51 | 193 |
| N=10,000, handle `to_vec()` | 0.09 | 0.28 | 0.34 | 0.68 | 5.7 | 0.34 | 0.93 | 0.80 | 1.7 | 4.0 | 4.2 | 5.5 | 2.0 | 52 |

### Pass-through `a() -> b(&mut) -> c(owned)` (ns per element)

| case | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart | C# | Node (wasm) | Node-API | Chromium | Firefox | Hermes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `Vec<u32>` N=100, copied | 0.19 | 0.45 | 0.65 | 3.6 | 6.9 | 1.9 | 4.8 | 3.5 | 2.3 | 11 | 12 | 20 | 10 | 14 |
| `Vec<u32>` N=100, handle | 0.19 | 0.63 | 0.63 | 1.3 | 3.4 | 0.61 | 2.2 | 1.7 | 1.4 | 3.0 | 1.7 | 2.8 | 3.3 | 7.7 |
| `Vec<u32>` N=10,000, copied | 0.11 | 0.22 | 0.33 | 2.2 | 0.59 | 0.47 | 1.8 | 1.1 | 0.98 | 1.5 | 1.2 | 4.2 | 1.6 | 1.2 |
| `Vec<u32>` N=10,000, handle | 0.11 | 0.11 | 0.11 | 0.14 | 0.17 | 0.11 | 0.20 | 0.15 | 0.12 | 0.46 | 0.15 | 0.45 | 0.56 | 0.21 |
| `BTreeMap<u32, u32>` N=100, copied | 5.2 | 13 | 14 | 52 | 86 | 15 | 23 | 33 | 17 | 52 | 61 | 68 | 72 | 219 |
| `BTreeMap<u32, u32>` N=100, handle | 5.2 | 4.9 | 4.5 | 5.1 | 7.4 | 4.5 | 6.7 | 5.5 | 5.2 | 8.3 | 5.7 | 8.5 | 9.7 | 12 |
| `BTreeMap<u32, u32>` N=10,000, copied | 6.7 | 18 | 18 | 53 | 160 | 19 | 23 | 35 | 19 | 49 | 70 | 40 | 59 | 275 |
| `BTreeMap<u32, u32>` N=10,000, handle | 6.7 | 5.8 | 5.6 | 5.7 | 5.9 | 5.7 | 6.0 | 5.6 | 5.5 | 5.7 | 7.6 | 6.5 | 7.5 | 6.0 |

### Batch read of 32 ready 100 B frames (ns per frame)

| case | Rust | C | C++ | Kotlin | Python | Swift | Go | Dart | C# | Node (wasm) | Node-API | Chromium | Firefox | Hermes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| owned `Vec` returned each call | 16 | 27 | 31 | 74 | 164 | 113 | 112 | 77 | 57 | 640 | 1,000 | 539 | 346 | 892 |
| reused handle, `timestamp(i)` and `payload(i)` | 22 | 43 | 49 | 125 | 261 | 100 | 188 | 123 | 88 | 256 | 670 | 197 | 309 | 1,187 |
| reused handle, `to_vec()` | 22 | 37 | 41 | 88 | 178 | 124 | 122 | 113 | 68 | 574 | 985 | 535 | 408 | 898 |

### Instruction counts (per operation)

`just ffi count run` on the same build, one round under Valgrind, which counts the same on
every run: Python makes a tenth of the others' operations, and Node's run is its first,
before the JIT warms, so its rows count more than its wall time suggests.

| case | Rust | C | C++ | Python | Node (wasm) |
|---|---|---|---|---|---|
| fill `Vec<u8>`: copied / handle / `to_vec()` | 90 | 335 / 205 / 452 | 353 / 205 / 462 | 5,083 / 3,253 / 4,775 | 9,280 / 4,635 / 8,954 |
| fill `Vec<u32>`: copied / handle / `to_vec()` | 157 | 466 / 266 / 543 | 706 / 266 / 767 | 7,256 / 3,265 / 6,918 | 10,474 / 4,274 / 10,631 |
| iteration N=10: list / `get(i)` / `to_vec()` | 21 | 30 / 92 / 65 | 47 / 92 / 83 | 684 / 1,939 / 912 | 1,125 / 2,665 / 2,341 |
| iteration N=100: list / `get(i)` / `to_vec()` | 5.0 | 7.5 / 59 / 12 | 9.8 / 59 / 14 | 132 / 1,506 / 156 | 527 / 2,041 / 275 |
| iteration N=10,000: list / `get(i)` / `to_vec()` | 3.3 | 5.1 / 55 / 9.1 | 9.1 / 55 / 13 | 190 / 1,646 / 193 | 179 / 1,439 / 157 |
| pass `Vec<u32>` N=100: copied / handle | 6.6 | 12 / 11 | 17 / 11 | 161 / 69 | 297 / 336 |
| pass `Vec<u32>` N=10,000: copied / handle | 4.4 | 13 / 4.5 | 21 / 4.5 | 31 / 5.6 | 50 / 17 |
| pass `BTreeMap` N=100: copied / handle | 138 | 339 / 124 | 383 / 124 | 2,376 / 182 | 3,447 / 620 |
| pass `BTreeMap` N=10,000: copied / handle | 154 | 387 / 137 | 418 / 137 | 3,397 / 141 | 1,754 / 163 |
| batch: owned / `timestamp(i)`+`payload(i)` / `to_vec()` | 135 / 179 | 371 / 373 / 450 | 398 / 385 / 474 | 4,330 / 5,077 / 4,136 | 8,998 / 9,843 / 8,640 |

### What the tables say

1. **A `&mut` of a container is a handle's best case.** Copied in and written back, a fill
   of 100 bytes costs 1.4 to 7 times what one handle call does in every managed binding:
   Kotlin 148 against 54 ns, Swift 92 against 22, Go 146 against 80, Node-API 678 against
   87, Chromium 551 against 78. The copy loses the buffer's capacity too, so the language
   allocates a new list each call. C and C++ alone pay for the handle, 6 to 7 ns a call,
   though it runs fewer instructions (205 against 335). Their bytes row copies nothing: each
   loop passes back the owned buffer Rust last returned, whose allocation Rust reuses as the
   sole owner's, so it times an ownership transfer and writeback against the borrow's two
   atomic read-modify-writes, which cost more cycles.
2. **Reading every element is a native list's best case.** A `get(i)` per element is a
   handle call per element, 10 to 280 ns, so it never iterates. Copying the whole vector
   out in one `to_vec()` comes within 40% of a returned list in every binding only at
   N=10,000; at N=100 it costs up to 2.4 times as much (C, Dart), and at N=10 the handle's own creation and free make it
   1.5 to 5.6 times slower in every binding but Chromium, 40 to 1,050 ns per handle, which a
   returned list never pays. So a handle only for reading costs more than it saves.
3. **Keeping a value in Rust between Rust calls saves its rebuilds.** A `BTreeMap` copied
   through a language costs 2 to 50 times Rust's own work, since each crossing rebuilds the
   tree, and as a handle it costs Rust's own, 5 to 12 ns an entry in every binding. A
   `Vec<u32>` copied costs 2 to 10 times a handle's, 0.2 to 20 ns an element. moq's API
   takes and returns no map, and its streaming `Vec` pass-throughs are two frame-vector
   workloads, both untimed here, one vector a chunk or group crossing twice (a setup one,
   `Versions::alpns` into `Listener::with_protocols`, runs once). A video
   codec's `Split::decode` returns a `Vec<mux::container::Frame>` that its `Import::decode`
   takes (AV1, H.264, and H.265, as moq's CLI chains them for AVC3), and
   `fmp4::Muxer::read` returns one a fetched group's `Muxer::fragment` takes as a
   `&[Frame]`. Either way a binding caller lifts and lowers every frame's record, and copies
   its payload where the binding copies bytes: three times for a short one in Dart, out to
   a `Uint8List`, into the call's arena, and into Rust's `Bytes`.
4. **A reused batch saves Rust's allocation, not the language's work.** Each frame's payload
   and timestamp still become the language's own values, so a handle read frame by frame,
   two calls a frame, is the slowest in every native binding but Swift, where it is the
   fastest (100 against the owned return's 113 ns), and in every native binding its bulk
   `to_vec()` costs 9 to 47% more than the owned return. The handle is what lets `read_batch` take
   its `&mut Vec` in a future at all, and keeps a cancelled read's partial changes in Rust as
   moq's API wants ([kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)), but
   it moves no batch faster. On the wasm engines and Node-API the per-frame row costs less
   than the owned one (197 to 670 against 346 to 1,000 ns), but it is selective access, not
   the same output: it skips each frame's `Instant` and reads one byte through an
   `std.Bytes`, which Node-API lends, where the owned row lifts every field into a
   `Uint8Array` of its own. So it shows what a TypeScript caller saves by reading less of a
   frame, as #1112's Node profile of payload copies found, not that a handle is faster.
   Hermes, whose calls cost the most, is the exception.
5. **Kotlin's `UIntArray` needs an opt-in.** Every `Vec<u32>` crosses as `UIntArray`, which
   Kotlin 2.4 still marks `@ExperimentalUnsignedTypes`, so a caller compiling with
   `-Werror` must opt in at each use.

### Glue size

Each prototype handle type exports 9 C functions (`free`, `drop`, `default`, `new`, `len`,
`is_empty`, `get`, `to_vec`, `extend_from_slice`). Summed from the release libraries'
symbols, one costs 7.0 KiB in the C ABI library with Dart's glue, 5.6 KiB in Kotlin's JNI
library, 9.2 KiB in the CPython extension, and at least 0.8 KiB in the Node-API addon, which
inlines most of it into its dispatch: 0.6 to 1 KiB a method a flavor, beside 27 to 32 MiB
of `.text` a library and the 8.15 MiB of glue
[binding package size](/bench/ffi/README.md#package-sizes) counts. A full `rs.Vec<T>` of about 16
methods would cost 12 to 16 KiB a `T` a library. moq's export crosses 49 distinct `Vec<T>`
element types today, 0.6 to 0.8 MiB if each were one, 7 to 10% more glue. But it takes only
eight `&mut` containers, all byte buffers (`Frame::encode`, the codec configs' `parse`,
varint `decode_quic` and `encode_quic`, and `length_prefixed_to_annexb`), and
`read_batch` would add one `Vec<(Timestamp, Bytes, Instant)>`: two instances, about 30 KiB.

## Check-once audit

[AGENTS.md](/AGENTS.md) wants a value Rust cannot hold to fail once, where it converts to
the runtime's type, never in a call. From [rust2-ffi's binding rules](../../ffi/README.md),
where each binding checks today:

| value | C, C++ | Kotlin | Python | Swift | Go | Dart | C# | TypeScript (web, Node, RN) |
|---|---|---|---|---|---|---|---|---|
| `String` in | each call, aborts | each call: a lone surrogate throws | each call: a lone surrogate raises | once: `String` holds no lone surrogate | each call: not UTF-8 errs, so every call taking text returns `error` | each call: a lone surrogate throws | once: `Str` | each call: `isWellFormed` throws |
| `char` | each call, aborts | each call: an `Int` | each call: a `str` of one | once: `Unicode.Scalar` | each call: a `rune` | each call: a `String` of one | once: `Scalar` | each call: a number |
| `NonZero<T>` | each call, aborts | each call | each call | once: `NonZero<T>` | each call | each call | once: `NonZeroU16`... | each call |
| `usize`, `isize` | native | each call, against the library's width | each call | native `UInt` | native `uint` | `U64`, each call on 32-bit | native `nuint` | `std.u64` on Node and RN, each call on 32-bit |
| `u128` | `moq_u128` | each call: `BigInteger` range | each call: `int` range | once: `U128` | once: `rt.U128` | each call: `BigInt` range | once: `U128` | each call: `std.u128` is checked when made, and again as Node-API and RN write it |
| `i128` | refused | refused | refused | refused | refused | refused | refused | refused |
| narrower integers | native | native unsigned types | each call: `int` range | native | native | each call: `int` range | native | each call: number range |

Swift and C# already hold the rule in the language, but the glue's own `from_utf8` still
checks every string in every binding, theirs included, a pass over its bytes a runtime
`rs.Str` made once would let the glue skip. The rest check strings, `char`, and `NonZero`
in each call. Of those, text is the costly one and the only one that changes an API: each call
encodes the string to UTF-8 again, a copy a runtime `rs.Str` holding Rust's own UTF-8 would
make once, and Go returns an `error` from every call taking text only because of it. The
integer rows differ in kind: Python's `int`, JavaScript's number, and Dart's `int` hold no
fixed width, so a range check at the call is the only conversion there is, and a wrapper
object per integer would cost a Python call 30 to 50 ns where the check costs one; and an
untyped JavaScript or Python caller can pass anything, so the glue must check at the call
for Rust's safety whatever the types say.

## Answers to the spike's design calls

1. **Where a handle beats a native value, and hybrid internals.** A handle wins wherever a
   container stays in Rust across a call: every `&mut` of one (1.4 to 7 times in the managed
   bindings, and the only way into a future, a `Poll`, an `Option<&mut>`, a callback, or a
   `&mut [T]`), and a value passed from one Rust call to the next. A native value wins
   wherever the language reads it: a returned `Vec`, `String`, or `Bytes`, and a record's
   field. The line falls by signature, not by size: no case's winner changed between 10 and
   10,000 elements but where the handle's own creation dominated. A returned value passed
   straight into another call, as moq's video `Split` into `Import` or fMP4 `read` into
   `fragment`, falls on the native
   side under this rule and pays its copies; that choice is left to the maintainer in
   [mutable containers](/quest/m1/ffi-rs/mut-containers.md). So recommended: `&mut` of
   a container crosses as `rs.Vec<T>` (and `rs.String`, `rs.BytesMut`), the caller making one
   and reusing it, with `len`, `get`, `to_vec`, `copy_into`, and `extend` for bulk access;
   a container by value or returned stays the language's own. No hybrid internals behind
   `rs.Vec<T>`: copying below a size floor would only help C and C++'s 7 ns, and every
   `rs.Vec` exists because something mutates it in place.
2. **Records holding `rs.Vec` or `rs.String`.** None should: under answer 1 an `rs.*`
   handle appears only as a `&mut` parameter, so a record's field stays eager and native,
   as TypeScript's `std.Bytes` is today, and no record owns a resource or needs `close()`.
   42 of the 130 records and data enums moq exports hold text or bytes, and none holds a
   `Vec` but in a tuple, so handles there would make a third of moq's values disposable for
   no case this spike found faster. A `&mut self` method of an all-`pub` record writes back
   the caller's copy, as an opaque value's does today.
3. **Glue size.** Minimal per-`T` exports, emitted only for each `T` some export takes
   `&mut`: about 15 KiB a `T` a library, two `T`s for moq. A type-erased element vtable
   (one shared set of C functions over a raw vector and a descriptor of size, alignment,
   drop, and clone a `T`) would bound the glue for an API with many mutable element types,
   at an indirect call per element, a nanosecond or two inside a 10 to 280 ns crossing;
   nothing measured here needs it, so it waits until an export's `rs.Vec` instances pass
   the [binding package size](/bench/ffi/README.md#package-sizes) budget.
4. **Wrappers and aliases, and `Result`.** A lossless scalar is the language's own type
   (`rs.Bool` an alias of `bool`, `rs.U32` of `UInt` or `u32`). A runtime type crosses
   where the language's own can hold a value Rust cannot and a check once saves work or an
   API's `error`: `rs.Str` for text in Kotlin, Python, Go, Dart, and TypeScript, as C#'s
   `Str` does; `NonZero` and `char` as zero-cost checked wrappers where the language has
   them (a Kotlin value class, a Dart extension type, a Go named struct); `rs.U128` and
   `rs.I128` where no native type is 128-bit, and a checked `NonZero` wrapper over each for
   `NonZero<u128>` and `NonZero<i128>`. In Python and untyped JavaScript a range check
   stays in the call, the only conversion those values have, which [AGENTS.md](/AGENTS.md)
   would need to say. `Result<T, E>` at a function's top stays what each language does
   today: thrown in Kotlin, Python, Swift, Dart, and C#, `error` in Go, and a value in C,
   C++, and TypeScript; `rs.Result<T, E>` is a value only where a `Result` sits inside
   another type (a field, a list, an `Option`, a closure's return), and `Result<T, ()>`
   throws or returns the runtime's unit error. `Option<Option<T>>` is `rs.Option` only for
   its inner level, where a nullable would merge `Some(None)` with `None`.
