# [L] Spike rs.* std wrappers, &mut crossings, and check-once types

## Goal

Produce a measured design report comparing handle-backed `rs.*` standard-library wrappers against today's native-copy crossings across `rust2-ffi`'s bindings (C, C++, Kotlin, Swift, Python, Go, Dart, C#, and TypeScript web/Node/React Native) on latency, throughput, and generated glue size, and recommend the exact ABI and type rules before adopting any breaking change.

## Plan

Decided 2026-11-29 (maintainer, `/quest-plan` in rust2):

- ✅ Scope covers the full std wrapper, `&mut` gap, and [AGENTS.md](/AGENTS.md) check-once alignment surface (rejected: containers and `&mut` only; `rs.Vec` only first).
- ✅ Supersedes [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112)'s `future-mut-value` once this report lands; use `moq-net`'s `read_batch(&mut Vec<(Timestamp, Bytes, Instant)>, max)` as a benchmark case here instead of designing a separate future-only handle layer (rejected: keeping `future-mut-value` independent).

### Type surface to evaluate

1. **Handle-backed std containers and mutable slices**:
   - `rs.Vec<T>` (with `&mut Vec<T>` in sync, async, `Poll`, `Option<&mut Vec<T>>`, callbacks, and returned lent `&T`, plus `&mut [T]` / `&mut [u8]` borrowing an `rs.Vec<T>` or `rs.SliceMut<T>` in place without copy-in/copy-out or spare-capacity loss).
   - `rs.String` / `rs.Str`, `rs.Bytes` / `rs.BytesMut`, `Box<[u8]>`, `rs.BTreeMap<K, V>`, `rs.BTreeSet<T>`, `rs.HashMap<K, V>`, `rs.HashSet<T>`, `rs.VecDeque<T>`, and lazy `rs.Iter<T>`.
   - `Vec<T>` (and other `rs.*` types) allowed as generic type arguments (e.g. `Cell<Vec<String>>`).
2. **Value and ownership gaps**:
   - `rs.Option<T>` (allowing `Option<Option<T>>` where native nullables collapse `Some(None)` and `None`).
   - `rs.Result<T, E>` as a value (allowing `Result` in structs, collections, and closures, plus `Result<T, ()>`).
   - `Arc<ExportedType>`, `i128` / `NonZero<u128>` / `NonZero<i128>`, non-`u8` `[T; N]` parameters, and `&mut self` on all-`pub` Records and Enums (handle promotion vs writeback).
3. **`AGENTS.md` check-once alignment**:
   - Audit every binding where native types currently re-validate inside each call instead of once at conversion into a runtime type: Kotlin, Python, Go, Dart, and TypeScript (`String` lone surrogates or non-UTF-8, `char`, `NonZero<T>`, `usize`/`isize` on 32-bit targets, `u128`).
   - Keep lossless primitives as native type aliases (`rs.Bool`, `rs.U32`, etc.) where converting to Rust can never fail.

### Workloads and measurements

Prototype and measure across the full `just ffi bench` binding list (C, C++, Kotlin, Swift, Python, Go, Dart, C#, and TypeScript over web/wasm32, Node-API, and React Native/Hermes), using `just ffi bench` for wall and CPU times and `just ffi count run` for instruction counts on supported rows:

1. **In-place mutation and async reuse**:
   - Async batch read: `moq-net`'s `read_batch(&mut Vec<(Timestamp, Bytes, Instant)>, max)` using handle-backed `rs.Vec` reuse against an owned-return async batch baseline (`async fn read_batch(&mut self, max: usize) -> Vec<(Timestamp, Bytes, Instant)>`) that the current exporter can generate (`ffi/src/collect.rs` refuses `&mut` value writeback in futures).
   - Synchronous append loops: `&mut Vec<u8>` and `&mut Vec<u32>` append loops comparing handle-backed `rs.Vec` in-place reuse against today's copy-in/copy-out writeback.
2. **Host-side iteration (`N = 10, 100, 10_000`)**: per-element FFI access vs bulk `fromNative()` / `toNative()` / `copyInto()` on `rs.Vec<T>` vs today's native list.
3. **Rust-to-Rust pass-through**: `a() -> Vec<T>` / `BTreeMap<K, V>` -> `b(&mut ...)` -> `c(...)`, measuring avoided copies and `O(N log N)` map rebuilds.
4. **Glue binary size on the `moq` stand-in**: compare a minimal monomorphized per-`T` C/JNI/N-API surface against a type-erased element descriptor/vtable over shared runtime code, measured against [codegen size](/quest/m1/ffi-size/codegen-size.md)'s baseline.

### Open design calls the report must answer

1. Where handle-backed `rs.Vec<T>` / `rs.String` beat native values per binding, and whether `rs.Vec<T>` should use hybrid internals (like `Bytes` copying below a measured size floor when not mutated) behind one stable `rs.Vec<T>` API.
2. Disposal semantics for Records holding `rs.Vec` or `rs.String` (resource-owning records with `close()`/`Dispose()`/nursery vs eager materialization inside records as TypeScript's `rt.Bytes` does today).
3. Minimal per-`T` exports vs type-erased element vtable for keeping glue size bounded.
4. Which `rs.*` types become runtime wrappers vs native aliases per language, and how `Result<T, E>` behaves at top-level returns (thrown exception vs `rs.Result` value).

Record the report in `bench/ffi/README.md` (or a dedicated section linked from it) and propose the follow-up implementation quests (plus retiring or updating `quest/m2/future-mut-value.md` once [kixel-ai/rust2#1112](https://github.com/kixel-ai/rust2/pull/1112) settles).

## Related

- [Shrink generated glue and native links](/quest/m1/ffi-size/codegen-size.md) - glue size budget for monomorphized `rs.Vec<T>` and map exports
- [Frame delivery](/quest/m2/frame-delivery.md) - `read_batch(&mut Vec<...>)` is a primary benchmark workload and waits on `&mut Vec` in a future
