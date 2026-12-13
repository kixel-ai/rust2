# [M] Implement rust2-zlib with native zlib-rs, browser WASM backend, and differential harness

## Goal

The `rust2-zlib` crate (or `rust2_web::zlib`, per the epic's crate-placement pick) builds
in the root stable workspace with `#![forbid(unsafe_code)]`, implements the streaming
DEFLATE/zlib/gzip API over native `zlib-rs` and a standalone zero-import `zlib-rs` WASM
module behind `#[wasm_bindgen]` global imports, and passes a 3-way differential harness
(native `zlib-rs`, `wasm-bindgen`, and `rust2-ts`) with identical reports and zero
environment variables or `ts.toml` `[bind]` entries.

## Plan

Follow the settled architecture in [the zlib epic](/quest/m4/zlib/README.md):

- **Standalone WASM core (`web/zlib/wasm/`):**
  - Own workspace and `Cargo.lock` pinning `zlib-rs` (`default-features = false, features = ["rust-allocator"]`), `#![no_std]` + `alloc`, `crate-type = ["cdylib"]`, `panic = "abort"`, `lto = true`, targeting `wasm32-unknown-unknown` with **zero host imports**.
  - Export `memory`, `alloc(len) -> ptr`, `dealloc(ptr, len)`, `abi_version() -> u32`,
    `zlib_rs_version_ptr() -> ptr`, `zlib_rs_version_len() -> usize`,
    `deflate_new(level, window_bits) -> handle`, `deflate_reset(handle)`,
    `deflate_free(handle)`, `deflate_step(handle, in_ptr, in_len, out_ptr, out_len, flush, meta_ptr) -> i32`,
    `inflate_new(window_bits) -> handle`, `inflate_reset(handle, window_bits)`,
    `inflate_free(handle)`, and `inflate_step(handle, in_ptr, in_len, out_ptr, out_len, flush, meta_ptr) -> i32`.
  - Write `(consumed: u32, produced: u32, dict_id: u32)` into `meta_ptr` on every step
    (including error returns) so a single synchronous call returns all metadata without
    JS object allocations and keeps `total_in`/`total_out` exact on error paths.
  - Handle `window_bits` encoding for `Format::Raw` (`-wbits`), `Format::Zlib` (`wbits`),
    and `Format::Gzip` (`16 + wbits`), and preserve custom `window_bits` and format on
    `inflate_reset` (re-initializing `zlib_rs::Inflate` where `Inflate::reset` would
    otherwise reset to default 15-bit raw/zlib).
- **Public crate (`web/zlib/`, `#![forbid(unsafe_code)]`):**
  - Expose `Format`, `Level` (`0..=9`), `WindowBits` (`9..=15`), `EncoderConfig`,
    `DecoderConfig`, `CompressFlush`, `DecompressFlush`, `Status`, `Step`, `Error`,
    `Encoder`, `Decoder`, `init`, and `is_initialized`.
  - Native + WASI backend (`cfg(not(all(target_family = "wasm", target_os = "unknown")))`):
    wraps boxed `zlib_rs::Deflate` / `zlib_rs::Inflate` directly (`zlib-rs` with
    `default-features = false, features = ["std"]`, no `flate2`); `init` is an async
    no-op returning `Ok(())` and `is_initialized()` is `true`.
  - Browser backend (`cfg(all(target_family = "wasm", target_os = "unknown"))`):
    - Declares its own `#[wasm_bindgen]` global imports (`WebAssembly`,
      `WebAssembly.Instance`, `WebAssembly.Memory`, `Uint8Array`, `ArrayBuffer`,
      `DataView`, `atob`, and structural `Exports`) plus `js_sys::Promise` /
      `wasm_bindgen_futures::JsFuture` — no `web-sys`, no `module =`/`raw_module =`/`inline_js =`.
    - `init` awaits `WebAssembly.instantiate` (from the embedded base64 `&'static str`
      in `rust2-zlib-wasm` or the caller-supplied bytes/streaming `Response` per the epic
      pick), verifies `abi_version()` and `zlib_rs_version` against the compile-time pin
      (failing with `Error::Load` naming both versions on mismatch), and caches the
      instance in a module-level `RefCell<Option<Instance>>`.
    - Reuses linear-memory staging buffers across calls, copies only `input` in and only
      `output[..produced]` out (never copying `output` into WASM), updates `total_in` /
      `total_out` on every call, and frees the handle in `Drop` (no `close()`).
    - Local dev and `just ci` prebuild `web/zlib/wasm/` into `target/` (no binary
      committed to git).
- **Differential harness (`web/zlib/harness/` + `nightly/ts/fixtures/zlib`):**
  - Merge gate (`just ci`): compares deterministic reports across native Rust (`cargo test`),
    `wasm-bindgen` in Node, and `rust2-ts` in Node (with zero `[bind]` entries and no
    `RUST2_TS_FLATE`; roots-only `ts.toml` until [ts-configless](/quest/m4/ts-configless.md)
    retires `--config`), plus TS snapshot and strict `tsc`.
  - Nightly Chromium (`nix develop .#bench`): runs the `wasm-bindgen` and `rust2-ts`
    builds on the browser main thread (confirming `init().await` clears Firefox/Safari's
    4 KiB synchronous compilation limit). Record a local Chromium run in the PR's
    `## Validation`.
  - Report cases:
    - `Level` and `WindowBits` bounds (valid edges and out-of-range `Error::Range`).
    - Web `Error::NotInitialized` before `init().await`, idempotent repeated `init().await`,
      and `Error::Load` on ABI / `zlib-rs` version mismatch.
    - All formats (`Raw`, `Zlib`, `Gzip`), flush modes (`CompressFlush` and
      `DecompressFlush`), `reset`, compressing past `StreamEnd` -> `Error::Stream` then
      `reset`, and `Error::NeedsDictionary(adler32)`.
    - `moq-net` framing cases ported from `nightly/ts/fixtures/flate/src/frames.rs` and
      `rs/moq-net/src/model/flate/test.rs`: shared per-group window, stripped/re-appended
      `00 00 ff ff` sync-flush marker, chunked segmented input, 1-byte zip-bomb probe
      capping `total_out <= declared + 1`, final-block `Status::StreamEnd` rejection,
      corrupted/truncated/garbage inputs (`Error::Data`), `window_bits = 9` at levels 1
      and 9, and the 31,751+ byte incompressible sync-flush case (`Frommi/miniz_oxide#210`).
    - Drop / `[Symbol.dispose]` loop proving repeated stream creation/drop does not leak
      WASM linear memory.

## Related

- [Configless rust2-ts](/quest/m4/ts-configless.md) - retires the fixture's roots-only `ts.toml`
- [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) - downstream consumer switching to this crate
