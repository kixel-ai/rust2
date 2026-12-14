# [S] Core Web Platform and TypeScript boundary ergonomics in @rust2/std

## Goal

Extend `@rust2/std` and generated Web TypeScript bindings (`web/`, defining the shared boundary contract that `rust2-ts` adopts in [prune-std-and-boundary-ref](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md), plus native Node-API equivalents in `node/` where they apply) with `call.withSignal(signal)` on `std.Call<T>`, strict transferable `Uint8Array<ArrayBuffer>` vs `ReadonlyBytes` typing on owned byte copies, `Iterator.prototype` inheritance on owned-item lazy iterators, and `isolatedDeclarations` + `erasableSyntaxOnly` verification before `moq` locks v1.

Non-goals: `std.scopedAsync` (moved alongside `std.scoped` to [ffi-ergonomics/ts-ergonomics.md](/quest/m2/ffi-ergonomics/ts-ergonomics.md)), adding a trailing `{ signal?: AbortSignal }` parameter to every exported async function, auto-wiring Rust `async fn close` methods to `Symbol.asyncDispose`, Web Streams adapters (split to [web-streams](/quest/m1/web/web-streams.md)), or introducing external runtime dependencies into `@rust2/std`.

## Plan

Decided 2026-12-07 and 2026-12-10, amended 2026-12-13 (maintainer, `/quest-plan` in `rust2`):
- ✅ Add `call.withSignal(signal)` on `std.Call<T>` rather than a trailing `options?: { signal?: AbortSignal }` parameter on every exported async function, preserving 1:1 parameter arity across web and `rust2-ts` (rejected: trailing options parameter; per 2026-12-13 [js-bindings](/quest/m1/ffi-split/js-bindings.md), native `rust2-node` is separate from Web and adopts native Node-API equivalents rather than being forced onto Web's JS runtime or `.ts` wrappers).
- ✅ Keep Rust `Drop` strictly on `Symbol.dispose` (never auto-wiring Rust `async fn close` methods; `std.scopedAsync` / `Symbol.asyncDispose` moves alongside `std.scoped` to [ts-ergonomics](/quest/m2/ffi-ergonomics/ts-ergonomics.md)).
- ✅ Unify transferable owned byte arrays as standalone `Uint8Array<ArrayBuffer>` (never sharing an 8 KiB slab across `rust2-ts` boundaries, which [prune-std-and-boundary-ref](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md) enforces by emitting non-slab buffers at `rust2-ts` crate boundaries) and borrowed `&[u8]` as `ReadonlyBytes` (`Ref<[u8]>` with `.slice(): Uint8Array<ArrayBuffer>` and `std.copyBytes()`).

Decided 2026-12-14 (afk, `/quest-afk`, `AFK (unsure)`): the native Node-API rewrite referenced above moved from [js-bindings](/quest/m1/ffi-split/js-bindings.md) to [node-native-api](/quest/m1/node-native-api.md) pending `/quest-back`.

Implementation and verification:
- **`AbortSignal`:** add `withSignal(signal: AbortSignal): this` (immediate abort handling if `signal.aborted` is already true, plus listener cleanup on settle) to `std.Call<T>`, testing cancellation propagation and absence of listener leaks.
- **Transferable byte typing:** ensure owned byte copies returned by `std.Bytes.slice()`, `ReadonlyBytes.slice()`, and `std.copyBytes()` are typed strictly as `Uint8Array<ArrayBuffer>` (backed by standalone `ArrayBuffer`s safe for `WebTransport`, `WebCodecs`, `SubtleCrypto`, and `postMessage` transfer lists), distinct from `ReadonlyBytes` and `Uint8Array<ArrayBufferLike>` (`rust2-ts` crate-boundary non-slab emission and verification are implemented in [prune-std-and-boundary-ref](/quest/m4/ts-simplify/prune-std-and-boundary-ref.md)).
- **Native `Iterator` helpers:** make lazy owned-item iterators inherit from `Iterator.prototype` (when available) so callers get native lazy `.map()`, `.filter()`, `.take()`, and `.toArray()` while keeping `[Symbol.dispose]` (leaving borrowed `Ref<T>`/`RefMut<T>` iterators off `Iterator.prototype` so `.toArray()` cannot violate [iterators.md](/quest/m1/ffi-refs/iterators.md)'s no-synthesized-collect rule or escape a `with*` scope).
- **Type-checker hygiene:** verify all generated `.ts` / `.d.ts` output under `isolatedDeclarations` and `erasableSyntaxOnly` and benchmark `tsc` 7.0 (`tsgo`) type-checking time on large exports.

## Required

- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `ReadonlyBytes` and `std.Result` surface this extends
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides the lazy iterator classes that inherit from `Iterator.prototype`
