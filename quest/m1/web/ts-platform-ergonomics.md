# [M] Web Platform and TypeScript ergonomics in @rust2/std

## Goal

Extend `@rust2/std` and generated TypeScript bindings (`web/`, `node/`, `react-native/`, and `rust2-ts`'s boundary) with `call.withSignal(signal)` on `std.Call<T>`, zero-dependency Web Streams adapters (`std.readableStream`, `std.readableByteStream` with BYOB reader support, `std.writableByteStream`), strict `Uint8Array<ArrayBuffer>` vs `Uint8Array<ArrayBufferLike>` typing on owned/transferable byte copies, compile-time template-literal smart constructors (`std.ipv4`, `std.socketAddrV4`, `std.url`, plus runtime `try*` variants), `Iterator.prototype` inheritance on owned-item lazy iterators, `std.scopedAsync` (`Symbol.asyncDispose` / `await using` with `SuppressedError`), and `isolatedDeclarations` + `erasableSyntaxOnly` verification before `moq` locks v1.

Non-goals: adding a trailing `{ signal?: AbortSignal }` parameter to every exported async function, auto-wiring Rust `async fn close` methods to `Symbol.asyncDispose`, generating `readableStream(self)` on every stream module, or introducing external runtime dependencies into `@rust2/std`.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Place all v1-surface TS and Web Platform additions in `m1` before `moq` locks v1 (rejected: deferring to `m2`).
- ✅ Add `call.withSignal(signal)` on `std.Call<T>` rather than a trailing `options?: { signal?: AbortSignal }` parameter on every exported async function, preserving 1:1 Rust/rust2-ts parameter arity across web, Node, React Native, and `rust2-ts` (rejected: trailing options parameter).
- ✅ Provide `@rust2/std` adapters (`std.readableStream(iter)`, `std.readableByteStream(iter)` with BYOB reader support, and `std.writableByteStream(sink)`) rather than generating `readableStream(self)` on every exported stream type module (rejected: per-stream generated method).
- ✅ Limit `Symbol.asyncDispose` (`await using`) to `std.scopedAsync` / `AsyncDisposableStack` integration and Worker-hosted handles/instances (in [worker-proxy](/quest/m1/web/worker-proxy.md)), keeping Rust `Drop` strictly on `Symbol.dispose` (rejected: auto-wiring Rust `async fn close` methods).

Implementation and verification:

- **`AbortSignal`:** add `withSignal(signal: AbortSignal): this` (and immediate abort handling if `signal.aborted` is already true, plus listener cleanup on settle) to `std.Call<T>`, testing cancellation propagation and absence of listener leaks.
- **Web Streams:** implement `std.readableStream`, `std.readableByteStream` (supporting `type: "bytes"` and BYOB `getReader({ mode: "byob" })` so callers read directly into destination buffers, canceling the underlying Rust stream on `cancel()`), and `std.writableByteStream`, tested against browser/Node/Deno/Bun `ReadableStream`/`WritableStream` pipelines.
- **Transferable byte typing:** ensure owned byte copies returned by `std.Bytes.slice()`, `std.copyBytes()`, and `rust2-ts` owned byte arrays are typed strictly as `Uint8Array<ArrayBuffer>` (safe for `WebTransport`, `WebCodecs`, `SubtleCrypto`, and `postMessage` transfer lists), distinct from `ReadonlyBytes` and `Uint8Array<ArrayBufferLike>`.
- **Template-literal smart constructors:** add compile-time validated `std.ipv4(...)`, `std.socketAddrV4(...)`, and `std.url(...)` (plus runtime `tryIpv4`, `trySocketAddrV4`, `tryUrl` returning `std.Result`), validated at runtime too for untyped JS callers, with `tsc` negative compile-fail tests.
- **Native `Iterator` helpers & `std.scopedAsync`:** make lazy **owned-item** iterators inherit from `Iterator.prototype` (when available) so callers get native lazy `.map()`, `.filter()`, `.take()`, and `.toArray()` while keeping `[Symbol.dispose]` (leaving borrowed `Ref<T>`/`RefMut<T>` iterators off `Iterator.prototype` so `.toArray()` cannot silently violate [iterators.md](/quest/m1/ffi-refs/iterators.md)'s no-synthesized-collect rule or escape a `with*` scope), and add `std.scopedAsync` supporting `await using` and `SuppressedError`.
- **Type-checker hygiene:** verify all generated `.ts` / `.d.ts` output under `isolatedDeclarations` and `erasableSyntaxOnly` and benchmark `tsc` 7.0 (`tsgo`) type-checking time on large exports to confirm template-literal and Rank-2 `NoEscape` types stay fast.

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - defines `@rust2/std`'s `ReadonlyBytes`, smart constructors, `std.scoped`, and `std.Result` surface this extends
- [Lazy iterators](/quest/m1/ffi-refs/iterators.md) - provides the lazy iterator classes that inherit from `Iterator.prototype`
