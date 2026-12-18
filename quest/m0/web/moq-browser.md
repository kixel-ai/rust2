# [M] End-to-end moq browser integration gate on rust2-wasm

## Goal

Export `moq`'s Phase 1 protocol and model crate family (`moq-net`, `qmux`, `hang`, `moq-json`, `moq-msf`, `moq-e2ee`, `moq-auth`, `moq-stats`) through `rust2-wasm` as per-crate npm packages over one shared `.wasm` module wired to `rust2-web-transport` (`WebTransport`, `WebSocket`, `fetch`), prove real browser publish/subscribe sessions (including reconnect/GOAWAY, auth, and e2ee) in headless Chromium and Firefox, and measure shipped bytes, cold startup, and frame throughput so `moq` can retire its ~95k LOC hand-written JS protocol port.

Non-goals: retiring `moq`'s `js/watch` and `js/publish` WebCodecs/DOM/UI packages in this gate (Phase 2 builds on [web-media](/quest/m1/web-media/README.md)), editing `moq-dev/moq` directly from this repository, or reviving `rust2-ts` translation for `moq-net`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Gate `moq`'s Phase 1 JS-port retirement (~95k LOC across `js/{net,qmux,hang,json,msf,e2ee,auth,stats,clock}`) on a real end-to-end `rust2-wasm` browser suite in Chromium and Firefox using `rust2-web-transport` and web crate families, keeping `rust2-wasm` strictly off `wasm-bindgen`.

Implementation:
- Update `xtask/src/moq.rs`, `xtask/src/moq/common.rs.in`, `ffi/moq/`, and `ffi/surface/moq-web/` (once `moq.toml` advances past the downstream `wasm32-wasip1` crate-readiness commit from [moq-dev/moq#12466](https://github.com/moq-dev/moq/issues/12466)) to export the Phase 1 `moq` crate family with `rust2-web-transport` wired to `kixel-net::transport::poll` (`WebTransport`) and `qmux::transport` (`WebSocket`) plus `fetch` cert-hash dialing.
- Pack the shared `.wasm` + per-crate npm packages via `package.py web`, install them into a real browser harness, and verify in headless Chromium and Firefox:
  - End-to-end publish and subscribe of broadcasts, tracks, groups, frames, and datagrams over both browser `WebTransport` and `WebSocket` (`qmux`) against a native `moq-relay` / test server.
  - Cross-package zero-copy handle passing (`@moq/net` <-> `@moq/hang` <-> `@moq/json` <-> `@moq/e2ee` <-> `@moq/auth` <-> `@moq/stats`), `AbortSignal` cancellation (`call.withSignal`), Web Streams adapters, reconnect/GOAWAY, and `unload()` recovery.
- Record shipped `.wasm` + JS sizes (raw and gzipped/brotli), cold instantiation time, and frame throughput beside hand-written `@moq/net` in `bench/ffi/` so the maintainer has the full comparison numbers for the `@moq/net` cutover.

## Waiting

- moq-dev/moq: [Prepare moq crates for rust2-wasm browser cutover](https://github.com/moq-dev/moq/issues/12466) lands `wasm32-wasip1` feature-gating in `rs/qmux`, `rs/moq-auth`, and `rs/moq-stats` (and verifies `moq-net`, `hang`, `moq-json`, `moq-msf`, `moq-e2ee`) so `moq.toml` can advance to a pin exporting the full Phase 1 crate family.

## Required

- [Browser WebTransport, WebSocket, and fetch crate](/quest/m0/web/host-transport.md) - provides browser `WebTransport`, `WebSocket`, and `fetch` over `rust2-web-host`
- [Multi-crate npm package families over one shared .wasm](/quest/m0/web/crate-families.md) - emits per-crate npm packages over one shared `.wasm`
- [Web Streams adapters in @rust2/std](/quest/m0/web/web-streams.md) - provides Web Streams, `AbortSignal`, transferable byte typing, and ABI-2 `@rust2/std` surface
- [Seal @rust2/std Str UTF-8 invariants and skip throwaway Str decoding on Web](/quest/m0/web/trusted-utf8.md) - seals `@rust2/std` `Str` invariants before shipping v1 web packages
