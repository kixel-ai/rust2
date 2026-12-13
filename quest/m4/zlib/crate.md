# [M] Implement rust2-zlib with native zlib-rs, browser WASM backend, and differential harness

## Goal

The zlib crate/module (`rust2-zlib` at `web/zlib/`, or `rust2_web::zlib` per the epic's
crate-placement pick) builds in the root stable workspace with `#![forbid(unsafe_code)]`,
implements the streaming DEFLATE/zlib API over native `zlib-rs` and a standalone
zero-import `zlib-rs` WASM module behind `#[wasm_bindgen]` global imports, and passes a
3-way differential harness (native `zlib-rs`, `wasm-bindgen`, and `rust2-ts`) with
identical reports and zero environment variables or `ts.toml` `[bind]` entries.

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
  - Handle `window_bits` encoding for `Format::Raw` (`-wbits`) and `Format::Zlib`
    (`wbits`), and re-create `zlib_rs::Inflate` on `inflate_reset` when `window_bits != 15`
    (because `zlib_rs::Inflate::reset` resets to default 15-bit raw/zlib).
- **Public crate (`web/zlib/`, `#![forbid(unsafe_code)]`):**
  - Expose `Format` (`#[non_exhaustive]`: `Raw`, `Zlib`), `Level` (`0..=9`), `WindowBits`
    (`9..=15`), `EncoderConfig`, `DecoderConfig`, `CompressFlush`, `DecompressFlush`,
    `Status`, `Step`, `Error`, `Encoder`, and `Decoder`.
  - Native + WASI backend (`cfg(not(all(target_family = "wasm", target_os = "unknown")))`):
    wraps boxed `zlib_rs::Deflate` / `zlib_rs::Inflate` directly (`zlib-rs` with
    `default-features = false, features = ["std"]`, which implies `rust-allocator`, and
    zero `flate2`). Re-create `zlib_rs::Inflate` on `Decoder::reset` when
    `window_bits != 15` to match the WASM core. Keep the root workspace `Cargo.lock`
    pinned to the same `zlib-rs` version as `web/zlib/wasm/Cargo.lock`.
  - Browser backend (`cfg(all(target_family = "wasm", target_os = "unknown"))`):
    - Declares its own `#[wasm_bindgen]` global imports (`WebAssembly.Module`,
      `WebAssembly.Instance`, `WebAssembly.Memory`, `Uint8Array`, `ArrayBuffer`,
      `DataView`, `atob`, and structural `Exports`) — no `web-sys`, no
      `module =`/`raw_module =`/`inline_js =`.
    - Under the recommended **embedded** pick: reads `include_str!("zlib.wasm.b64")`
      (gitignored in repo; native builds never compile `src/web/`; `xtask` / fixture
      prebuild compiles `web/zlib/wasm/` and writes `web/zlib/src/web/zlib.wasm.b64`
      before `wasm32-unknown-unknown` builds in local dev and `just ci`). Lazily decodes
      and instantiates the module synchronously inside a `OnceCell` on first
      `Encoder::new`/`Decoder::new`, verifying `abi_version()` and `zlib_rs_version`
      against the compile-time pin. No `async fn init()`, no `js-sys::Promise`, no
      `wasm-bindgen-futures`, and no `Error::NotInitialized`.
    - Under the **external load** pick: adds `pub async fn init(source)` (via
      `WebAssembly.instantiate` / `instantiateStreaming` + `JsFuture`), `Error::NotInitialized`,
      and `Error::Load(String)` naming both versions on ABI/`zlib-rs` mismatch.
    - Reuses linear-memory staging buffers across calls, copies only `input` in and only
      `output[..produced]` out (never copying `output` into WASM), updates `total_in` /
      `total_out` on every call (including error paths), and frees the handle in `Drop`
      (no `close()`).
- **Differential harness (`web/zlib/harness/` + `nightly/ts/fixtures/zlib`):**
  - Merge gate (`just ci`): compares deterministic reports across native Rust (`cargo test`),
    `wasm-bindgen` in Node, and `rust2-ts` in Node (with zero `[bind]` entries and no
    `RUST2_TS_FLATE`; roots-only `ts.toml` until [ts-configless](/quest/m4/ts-configless.md)
    retires `--config`), plus TS snapshot and strict `tsc`.
  - Nightly Chromium (`nix develop .#bench`): runs the `wasm-bindgen` and `rust2-ts`
    builds on the browser main thread, verifying that real Chromium compiles and
    instantiates the ~60–120 KiB module cleanly on the main thread. Record a local
    Chromium run in the PR's `## Validation`.
  - Report cases:
    - `Level` and `WindowBits` bounds (valid edges and out-of-range `Error::Range`).
    - All formats (`Raw`, `Zlib`), flush modes (`CompressFlush` and `DecompressFlush`),
      `reset` (including `WindowBits(9)` on both `Encoder` and `Decoder`), compressing
      past `StreamEnd` -> `Error::Stream` then `reset`, and
      `Error::NeedsDictionary(adler32)`.
    - `moq-net` framing cases ported from `nightly/ts/fixtures/flate/src/frames.rs` and
      `rs/moq-net/src/model/flate/test.rs`: shared per-group window, stripped/re-appended
      `00 00 ff ff` sync-flush marker, chunked segmented input, 1-byte zip-bomb probe
      capping `total_out <= declared + 1`, final-block `Status::StreamEnd` rejection,
      corrupted/truncated/garbage inputs (`Error::Data`), `window_bits = 9` at levels 1
      and 9, and the 31,751+ byte incompressible sync-flush case (`Frommi/miniz_oxide#210`).
    - Drop / `[Symbol.dispose]` loop proving repeated stream creation/drop does not leak
      WASM linear memory, plus ABI/`zlib-rs` version mismatch rejection (and `NotInitialized`
      / idempotent `init` if the external-load pick is chosen).

## Related

- [Configless rust2-ts](/quest/m4/ts-configless.md) - retires the fixture's roots-only `ts.toml`
- [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) - downstream consumer switching to this crate
