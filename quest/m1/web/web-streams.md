# [S] Web Streams adapters in @rust2/std

## Goal

Add zero-dependency Web Streams adapters (`std.readableStream`, `std.readableByteStream` with BYOB reader support, `std.writableByteStream`) to `@rust2/std` before `moq` locks v1.

Non-goals: generating `readableStream(self)` on every exported stream type module, compile-time template-literal smart constructors (`std.ipv4`, `std.socketAddrV4`, `std.url`), or introducing external runtime dependencies into `@rust2/std`.

## Plan

Decided 2026-12-07 and amended 2026-12-10 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep `@rust2/std` Web Streams adapters in `m1` while dropping compile-time template-literal IPv4/SocketAddr/URL smart constructors (runtime parsing suffices and avoids unnecessary TS type-level complexity) (rejected: per-stream generated `readableStream` methods; keeping template-literal smart constructors).

Implementation:
- Implement `std.readableStream`, `std.readableByteStream` (supporting `type: "bytes"` and BYOB `getReader({ mode: "byob" })` so callers read directly into destination buffers, canceling the underlying Rust stream on `cancel()`), and `std.writableByteStream`.
- Verify against browser, Node, Deno, and Bun `ReadableStream`/`WritableStream` pipelines.

## Required

- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - provides `std.Call.withSignal`, strict `Uint8Array<ArrayBuffer>`, and `ReadonlyBytes` used by the Web Streams adapters
