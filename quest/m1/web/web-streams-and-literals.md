# [S] Web Streams adapters and template-literal smart constructors in @rust2/std

## Goal

Add zero-dependency Web Streams adapters (`std.readableStream`, `std.readableByteStream` with BYOB reader support, `std.writableByteStream`) and compile-time validated template-literal smart constructors (`std.ipv4`, `std.socketAddrV4`, `std.url`, plus runtime `try*` variants returning `std.Result`) to `@rust2/std` before `moq` locks v1.

Non-goals: generating `readableStream(self)` on every exported stream type module, or introducing external runtime dependencies into `@rust2/std`.

## Plan

Decided 2026-12-07 and 2026-12-10 (maintainer, `/quest-plan` in `rust2`): ✅ provide `@rust2/std` Web Streams adapters and template-literal smart constructors in `m1`, split from [ts-platform-ergonomics](/quest/m1/web/ts-platform-ergonomics.md) to keep each PR small and focused (rejected: per-stream generated `readableStream` methods; bundling 6 unrelated features into one PR).

- **Web Streams:** implement `std.readableStream`, `std.readableByteStream` (supporting `type: "bytes"` and BYOB `getReader({ mode: "byob" })` so callers read directly into destination buffers, canceling the underlying Rust stream on `cancel()`), and `std.writableByteStream`, tested against browser/Node/Deno/Bun `ReadableStream`/`WritableStream` pipelines.
- **Template-literal smart constructors:** add compile-time validated `std.ipv4(...)`, `std.socketAddrV4(...)`, and `std.url(...)` (plus runtime `tryIpv4`, `trySocketAddrV4`, `tryUrl` returning `std.Result`), validated at runtime too for untyped JS callers, with `tsc` negative compile-fail tests and `tsgo` compile-time performance verification.

## Required

- [Core Web Platform and TypeScript boundary ergonomics](/quest/m1/web/ts-platform-ergonomics.md) - provides `std.Call.withSignal`, strict `Uint8Array<ArrayBuffer>`, and `ReadonlyBytes` used by the Web Streams adapters
