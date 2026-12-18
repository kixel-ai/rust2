# [L] Browser WebTransport, WebSocket, and fetch crate over rust2-web-host

## Goal

Provide a `wasm32-wasip1` Rust crate at `web/transport/` (`rust2-web-transport`) built on `rust2-web-host` and `rust2-web-streams` (zero `wasm-bindgen`, zero `--cfg=web_sys_unstable_apis`) exposing poll-native, cancel-safe Rust APIs for browser `WebTransport` (streams, datagrams, priorities, close codes, stats), `WebSocket` (binary frames, subprotocols, backpressure, close codes—for `qmux`), and HTTP `fetch` (bytes, headers, abort-on-drop—for cert hashes and auth), verified against real servers in headless Chromium and Firefox.

Non-goals: depending on `moq` crates inside `rust2` (downstream `kixel-net::transport::poll` and `qmux::transport` trait adapters live in `moq-dev/moq` and in the `moq-browser` integration harness), native QUIC/TCP backends, or `wasm-bindgen` support.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Consolidate browser `WebTransport`, `WebSocket`, and `fetch` into `rust2/web/transport/` over `rust2-web-host` so `moq-net` and `qmux` run 100% in Rust on `wasm32-wasip1` with zero hand-written JS transport shim in `moq` and zero `wasm-bindgen` (rejected: keeping `WebTransport` in `moq-dev/web-transport` on `wasm-bindgen`; implementing a temporary TS transport bridge in `moq`).

Implementation:
- **WebTransport (`web_transport` module):**
  - Connect with `Url`, `serverCertificateHashes` (SHA-256 bytes), `allowPooling`, `congestionControl`, `requireUnreliable`, and `protocols` (negotiated subprotocol).
  - Poll-native state machines (`poll_accept_uni`, `poll_accept_bi`, `poll_open_uni`, `poll_open_bi`, `poll_recv_datagram`, `send_datagram`, `max_datagram_size`, `poll_closed`, `close(code, reason)`) plus `SendStream` (`poll_write`, `finish`, `reset(code)`, `set_priority` / `sendOrder`, `poll_closed`) and `RecvStream` (`poll_read`, `stop(code)`) backed by `rust2-web-streams` so abandoned polls never drop an accepted stream or chunk.
  - Expose `getStats()` metrics (RTT, bytes sent/received, packets lost/sent/received, estimated send rate where the browser reports them) and clean `WebTransportError` stream/session code extraction.
- **WebSocket (`web_socket` module):**
  - Connect with `Url` and negotiated subprotocols (for `qmux` drafts), `binaryType = "arraybuffer"`, poll-native binary message send/recv, `bufferedAmount` backpressure threshold, clean/error `close(code, reason)`, and `poll_closed`.
- **HTTP `fetch` (`fetch` module):**
  - Poll-native / `async` GET & POST returning status, headers, and body bytes, wired to a JS `AbortController` that aborts the in-flight request automatically when the Rust future is dropped.
- **Verification:**
  - Run automated tests in headless Chromium and Firefox against local WebTransport, WebSocket, and HTTP servers exercising uni/bi streams, datagrams, reset/stop codes, cert-hash pinning, WebSocket subprotocols and binary backpressure, fetch abort-on-drop, and clean teardown on `Drop`/`unload()`.

## Required

- [Typed rust2-wasm Web host imports and opaque JS handles](/quest/m0/web/host.md) - provides `JsHandle`, host-import wiring, and promise polling
- [Browser ReadableStream and WritableStream crate](/quest/m0/web/host-streams.md) - provides stream readers/writers for WebTransport uni/bi streams and datagrams

## Related

- [moq-dev/moq#12466](https://github.com/moq-dev/moq/issues/12466) - downstream `moq` crate adapters (`kixel-net::transport::poll` and `qmux::transport`) over this crate
