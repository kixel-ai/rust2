# rs.* standard library wrappers and multi-package rust2-ffi exports

## Goal

Measure and decide two structural changes to [rust2-ffi](/ffi/README.md) before `moq` commits to its first exported public API:

1. Wrapping Rust standard-library containers and checked types under `rs.*` names (giving full control over `&mut` in sync, async, slices, options, and callbacks, collections, value-position `Option`/`Result`, `Arc<ExportedType>`, `&mut self` on records/enums, and [AGENTS.md](/AGENTS.md)'s check-once lossless rules across all bindings), with lossless primitives kept as native type aliases.
2. Extracting a shared `rs` runtime package per binding language and splitting monolithic facades like `moq-ffi` into separate packages (`moq-net`, `moq-video`, `moq-audio`) that share `rs.*` types and cross-crate handles without vendoring duplicate runtimes.

Non-goals: changing [rust2-ts](/ts/README.md)'s JavaScript runtime or bundler model, breaking `moq`'s binding switch before spike measurements justify each ABI change, or dynamically linking Rust's unstable `libstd.so` across independently versioned releases.

Both spike reports have landed ([rs.* std wrappers](/bench/ffi/rs.md) and
[multi-package exports](/bench/ffi/multi-package.md)), and the maintainer settled every
open design pick. The runtime is the `rust2-std` crate. [Its per-language std packages](/quest/m1/ffi-rs/std-packages/README.md)
are in the tree, and [mutable containers](/quest/m1/ffi-rs/mut-containers.md), [value gaps](/quest/m1/ffi-rs/value-gaps.md),
[check-once types](/quest/m1/ffi-rs/check-once.md), and [moq per-crate packages](/quest/m1/ffi-rs/moq-packages.md)
all build on them. The first three build against the in-tree packages without waiting on their first registry publishes
(mutable containers still waits on [Ref and RefMut](/quest/m1/ffi-refs/references.md)); moq per-crate packages still wait
on the std-packages epic.

## Plan

Auditing `rust2-ffi` on 2026-11-29 found that crossing std collections and values by copy causes systemic refusals and overhead:

- `&mut` of a non-object value (`Vec`, `String`, `Bytes`, `BTreeMap`, records, enums) copies in and writes back out in sync calls (losing spare capacity and rebuilding collections on every call) and is refused outright in `async fn` / `Poll`, `Option<&mut T>`, callbacks, `&mut [T]` slices, returned borrows tied to `&mut`, and `&mut self` on all-`pub` structs and enums.
- `HashMap`, `HashSet`, `VecDeque`, `BinaryHeap`, `BytesMut`, `SmallVec`, `Box<[u8]>`, `Arc<ExportedType>`, `Option<Option<T>>`, `Result<T, ()>`, value-position `Result<T, E>`, `i128`, and non-`u8` `[T; N]` parameters are refused, and `BTreeMap`/`BTreeSet` rebuild `O(N log N)` on every crossing.
- Kotlin, Python, Go, Dart, and TypeScript still re-validate `String` (lone surrogates or non-UTF-8), `char`, `NonZero<T>`, `usize`/`isize`, and `u128` inside every call instead of once at conversion into a runtime type as [AGENTS.md](/AGENTS.md) requires.
- Every `rust2-ffi` export duplicates its own `rt.*` runtime types and helpers (and raw-source Kotlin builds outside Maven also duplicate `FastNative.kt`), preventing `moq-ffi` from splitting `moq-video` and `moq-audio` out of `moq-net` (both depend directly on `moq-net`, `moq-mux`, `hang`, `kio`, `bytes`, and `tokio`).

Decided 2026-11-29 (maintainer, `/quest-plan` in rust2):

- ✅ Plan both tracks together: spike-first `rs.*` std wrappers plus shared-`rs` multi-package splitting (rejected: `rs.*` wrappers only; multi-package splitting only; drop).
- ✅ Put the spikes in `m1`, with implementation quests gated on the spike reports (rejected: everything in `m2`, which would let `moq` switch on today's API and take a breaking migration right after; spikes and full implementation both in `m1`, which would hard-block `moq`'s switch before measuring).
- ✅ Supersede [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)'s `future-mut-value` once the `rs.*` spike reports, and use `moq-net`'s `read_batch(&mut Vec<(Timestamp, Bytes, Instant)>, max)` as a primary benchmark case in the spike (rejected: keeping a separate future-only handle layer in `future-mut-value`).
- ✅ Cover the full std wrapper, `&mut` gap, and [AGENTS.md](/AGENTS.md) check-once scope in the first spike, keeping lossless primitives as type aliases such as `rs.Bool` and `rs.U32` (rejected: containers and `&mut` only; `rs.Vec` only first).
- ✅ Extract a shared `rs` binding package and spike both native linking strategies side by side: (a) co-versioned Rust `dylib` on dynamic targets plus unified static/WASM builds on iOS/Go/web, and (b) independent C-ABI `cdylib`s (`--import api.json`) with self-freeing `rs` buffers (rejected: co-versioned `dylib` only; independent `cdylib`s only).

Coordination with other quests:

- `quest/m2/future-mut-value.md` (from [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)) is retired in favor of [mutable containers](/quest/m1/ffi-rs/mut-containers.md), which [frame delivery](/quest/m2/frame-delivery.md) now requires.
- [kixel-ai/rust2#1114](https://github.com/kixel-ai/rust2/pull/1114) ([binding package size](/bench/ffi/README.md#package-sizes)) establishes the glue size baseline that any `rs.*` wrapper ABI must stay within.
