# rust2-web-streams

Browser `ReadableStream` and `WritableStream` readers and writers for crates a
[rust2-ffi](../../ffi/README.md) web module runs: a `wasm32-wasip1` build with no
wasm-bindgen, over [`rust2-web-host`](../host/README.md)'s typed JavaScript objects and
promises.

- `ByteReader` reads a stream of `Uint8Array` chunks as bytes through its default reader,
  which any such stream takes, a `type: "bytes"` one included. Each byte is copied once, from the chunk straight into the caller's buffer or a `Bytes`, and what a chunk
  holds past it stays in JavaScript for the next read.
- `Reader<T>` yields each chunk whole as a `Chunk`: a `JsHandle` of any value, a `Js<C>` of
  the class `C`, such as an incoming `WebTransportBidirectionalStream`, or a `Bytes` of a
  `Uint8Array`, keeping a datagram's bounds.
- `Writer` writes bytes as `Uint8Array` chunks, or any value, each whole, waiting for the
  stream's `ready` while it pushes back, so the caller's buffer is untouched until a poll
  accepts it; a write the stream fails errors it, which the next write returns.
- `Error` classifies what a stream failed with: a `TypeError`, an `AbortError`, a
  `WebTransportError` of a stream with its code or of a session, or any other value, each
  keeping the value itself.

Each reads or writes through a poll function taking a `Context`, which a `kio::Waiter`'s
`context()` gives, with an `async` method beside it. A read or a wait for `ready` in
flight outlives a poll that is abandoned, as by a `select!` or a timeout, so no chunk is
lost. Dropping a reader cancels its stream, and dropping a writer closes its, flushing what
it queued; each releases the stream's lock. `cancel` and `abort` pass a reason instead.

The runtime implements it as the host module `rust2-web/streams@1` of
[`ffi/wasm/runtime/host.ts`](../../ffi/wasm/runtime/host.ts). Off the web no stream exists,
so the crate builds for every target, and a native build never holds one.

`ffi/fixtures/host` exercises it through `ffi/tests/streams.ts` on Node, Deno, and Bun
(`just ffi test web_streams`) and in headless Chromium, Firefox, and WebKit
(`just ffi browsers`).
