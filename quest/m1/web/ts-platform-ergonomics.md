# [S] Core Web Platform and TypeScript boundary ergonomics in @rust2/std

## Goal

Extend `@rust2/std` and generated TypeScript bindings (`web/`, `node/`, `react-native/`, and `rust2-ts`'s boundary) with `call.withSignal(signal)` on `std.Call<T>`, strict transferable `Uint8Array<ArrayBuffer>` vs `ReadonlyBytes` typing on owned byte copies, `Iterator.prototype` inheritance on owned-item lazy iterators, `std.scopedAsync` (`Symbol.asyncDispose` / `await using` with `SuppressedError`), and `isolatedDeclarations` + `erasableSyntaxOnly` verification before `moq` locks v1.

Non-goals: adding a trailing `{ signal?: AbortSignal }` parameter to every exported async function, auto-wiring Rust `async fn close` methods to `Symbol.asyncDispose`, Web Streams adapters or template-literal smart constructors (split to [web-streams-and-literals](/quest/m1/web/web-streams-and-literals.md)), or introducing external runtime dependencies into `@rust2/std`.

## Plan

Decided 2026-12-07 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Add `call.withSignal(signal)` on `std.Call<T>` rather than a trailing `options?: { signal?: AbortSignal }` parameter on every exported async function, preserving 1:1 parameter arity across web, Node, React Native, and `rust2-ts` (rejected: trailing options parameter).
- ✅ Limit `Symbol.asyncDispose` (`await using`) to `std.scopedAsync` / `AsyncDisposableStack` integration and Worker-hosted handles/instances (in [worker-proxy](/quest/m1/web/worker-proxy.md)), keeping Rust `Drop` strictly on `Symbol.dispose` (rejected: auto-wiring Rust `async fn close` methods).
- ✅ Unify transferable owned byte arrays as standalone `Uint8Array<ArrayBuffer>` (never sharing an 8 KiB slab across `rust2-ts` boundaries, which [prune-std-and-boundary-ref](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md) enforces by emitting non-slab buffers at `rust2-ts` crate boundaries) and borrowed `&[u8]` as `ReadonlyBytes` (`Ref<[u8]>` with `.slice(): Uint8Array<ArrayBuffer>` and `std.copyBytes()`).

Implementation and verification:
- **`AbortSignal`:** add `withSignal(signal: AbortSignal): this` (immediate abort handling if `signal.aborted` is already true, plus listener cleanup on settle) to `std.Call<T>`, testing cancellation propagation and absence of listener leaks.
- **Transferable byte typing:** ensure owned byte copies returned by `std.Bytes.slice()`, `ReadonlyBytes.slice()`, `std.copyBytes()`, and `rust2-ts` crate-boundary owned byte arrays are typed strictly as `Uint8Array<ArrayBuffer>` (backed by standalone, non-slab `ArrayBuffer`s safe for `WebTransport`, `WebCodecs`, `SubtleCrypto`, and `postMessage` transfer lists), distinct from `ReadonlyBytes` and `Uint8Array<ArrayBufferLike>`.
- **Native `Iterator` helpers & `std.scopedAsync`:** make lazy owned-item iterators inherit from `Iterator.prototype` (when available) so callers get native lazy `.map()`, `.filter()`, `.take()`, and `.toArray()` while keeping `[Symbol.dispose]` (leaving borrowed `Ref<T>`/`RefMut<T>` iterators off `Iterator.prototype` so `.toArray()` cannot violate [iterators.md](/quest/m1/ffi-refs/iterators.md)'s no-synthesized-collect rule or escape a `with*` scope), and add `std.scopedAsync` supporting `await using` and `SuppressedError`.
- **Type-checker hygiene:** verify all generated `.ts` / `.d.ts` output under `isolatedDeclarations` and `erasableSyntaxOnly` and benchmark `tsc` 7.0 (`tsgo`) type-checking time on large exports.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `ReadonlyBytes`, `std.scoped`, and `std.Result` surface this extends
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides the lazy iterator classes that inherit from `Iterator.prototype`
