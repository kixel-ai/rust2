# rust2-web-transport

Browser `WebTransport`, `WebSocket`, and `fetch` for crates a [rust2-ffi](../../ffi/README.md)
web module runs: a `wasm32-wasip1` build with no wasm-bindgen, over
[`rust2-web-host`](../host/README.md)'s typed JavaScript objects and promises and
[`rust2-web-streams`](../streams/README.md)' readers and writers. Each wait is a poll function
with an `async` method beside it, and what a poll that is abandoned, as by a `select!` or a
timeout, was waiting for is the next poll's, so no stream, datagram, or message is lost.

- `web_transport::Session::connect` opens a session to an `https:` URL with `Options`: pinned
  `server_certificate_hashes` (SHA-256), `allow_pooling`, `require_unreliable`,
  `congestion_control`, and the `protocols` offered, of which `Session::protocol` says the one
  picked. A session is shared by reference: `poll_accept_uni`, `poll_accept_bi`,
  `poll_open_uni`, `poll_open_bi`, `poll_recv_datagram`, and `poll_closed` take `&self` and a
  `kio::Waiter`, so any number of tasks wait at once. `send_datagram` never waits, queuing a
  datagram while the browser holds fewer than `DATAGRAM_BUFFER` (64 KiB) unsent, as its own
  writable pushes back past one. `close(code, reason)` cuts the reason to the 1024 bytes the
  peer receives at most, and `poll_closed` says how the session ended: `Error::Closed` with
  either side's code and reason, or `Error::Session` where it failed.
- `SendStream` writes bytes whole once the browser takes them, `finish`es, `reset`s with a
  code, and sets its `sendOrder` with `set_priority`; dropping one unfinished resets it with
  code 0, so the peer never takes a truncated stream for a whole one. `RecvStream` reads into
  a buffer or as `Bytes`, and `stop`s with a code; dropping one stops it. A stream's code is a
  byte, which browsers carry; Firefox wraps a larger one.
- `Session::stats` reports what `getStats()` does: bytes and packets sent, received, and
  lost, the round-trip times, and the estimated send rate, each where the browser reports it.
- `web_socket::WebSocket::connect` opens a socket offering `Options::protocols`, receiving
  `Message::Binary` and `Message::Text` whole. A send waits while the browser buffers more than
  `Options::buffer` bytes (64 KiB by default), as `bufferedAmount` says; `poll_ready` waits
  alone, as `qmux`'s transport asks. `close(code, reason)` fails as the browser refuses a code
  or reason, and `poll_closed` reports each close's code, reason, and cleanness.
- `fetch::fetch` sends an `http::Request` as the browser's `fetch()` does, CORS, cookies, and
  redirects included, reading its `http::Response` whole: the status, each header's bytes,
  and the body. A header the browser would leave out, such as `Cookie`, fails as
  `Error::Forbidden` rather than sending without it. Dropping the future aborts the request
  through its `AbortController`.

What a browser lacks fails as `Unsupported` rather than at run time: WebKit has no
`WebTransport`, and Chromium no `getStats` and no `sendOrder`. Dropping a session, socket, or
request closes or aborts it, as unloading the module does.

The runtime implements them as the host modules `rust2-web/webtransport@1`,
`rust2-web/websocket@1`, and `rust2-web/fetch@1` of
[`ffi/wasm/runtime/host.ts`](../../ffi/wasm/runtime/host.ts). Off the web each fails as
unsupported, so the crate builds for every target.

`ffi/fixtures/transport` exercises it through `ffi/tests/transport.ts`: requests and sockets
against `ffi/tests/transport_server.ts` on Node, Deno, and Bun (`just ffi test web_transport`),
and those and sessions against `ffi/tests/transport_server.py`'s loopback aioquic server in
headless Chromium, Firefox, and WebKit (`nix develop .#bench --command just ffi browsers`).
