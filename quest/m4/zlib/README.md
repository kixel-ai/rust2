# Rust-native zlib crate with native and WASM browser backends

## Goal

Give safe Rust an idiomatic, streaming DEFLATE/zlib/gzip compression API following the
[rust2-web](/quest/m4/web-types/README.md) pattern: no `JsValue`, no JS-shaped calls,
no environment variables, and no translator config. On native targets (including WASI
and `rust2-wasm`), it runs `zlib-rs` directly. On browser targets
(`wasm32-unknown-unknown`), it calls a standalone `zlib-rs` WASM module behind its own
`#[wasm_bindgen]` global imports so both `wasm-bindgen` and
[rust2-ts](/nightly/ts/README.md) execute the exact same safe Rust code and match native
`zlib-rs` byte-for-byte.

Non-goals:
- Using the browser's `CompressionStream`/`DecompressionStream` as the web backend
  (async-only, no synchronous per-frame sync flush, and incompatible with `moq-net`'s
  synchronous group framing).
- Shipping a plain `zlib-rs` wrapper crate (its `unsafe` internals cannot translate
  through `rust2-ts`).
- Shipping `zlib-rs`'s WASM as a `rust2-ts`-only npm package for stock `flate2`
  ([PR #1764](https://github.com/kixel-ai/rust2/pull/1764), parked as a draft and to be
  closed once this plan lands).
- Exporting the crate through `rust2-ffi` or migrating `moq-net` inside this repository
  (tracked cross-repo in [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623)).

## Plan

✅ Decided 2026-12-13 by the maintainer in `/quest-run` (comment on
[PR #1764](https://github.com/kixel-ai/rust2/pull/1764#issuecomment-7680108030)): rather
than packaging `zlib-rs`'s WASM as an npm dependency of `rust2-ts` translations of stock
`flate2`, build a `rust2-web`-style Rust-native compression API whose native backend runs
`zlib-rs` and whose `wasm32-unknown-unknown` backend embeds or loads `zlib-rs` WASM
behind its own `#[wasm_bindgen]` imports, then switch `moq-net` from `flate2`'s
`Compress`/`Decompress` to it. Rejected options: browser `CompressionStream`, a plain
`zlib-rs` wrapper crate, and the npm-package-only approach in #1764.

**Platform selection and safety.** Follows [rust2-web](/quest/m4/web-types/README.md):
- Lives in the root stable workspace (`#![forbid(unsafe_code)]` on the public crate).
- `cfg(all(target_family = "wasm", target_os = "unknown"))` selects the browser backend;
  `rust2-ts` compiles for `wasm32-unknown-unknown`, so both `wasm-bindgen` and `rust2-ts`
  select it with no config and no `--cfg=rust2_ts`.
- Every other target, including `wasm32-wasip1` (`rust2-wasm`), takes the native backend
  over `zlib-rs` directly (`default-features = false, features = ["std"]`), with zero
  `flate2` dependency and zero nested WASM overhead.
- Backend dependencies are target-gated so native builds never pull in `wasm-bindgen`
  and browser builds never pull in `zlib-rs`'s Rust source.

**Streaming API (short module-scoped names).** Covers every requirement of `moq-net`'s
`draft-lcurley-moq-flate` framing (`rs/moq-net/src/model/flate.rs` and `test.rs`: raw
DEFLATE, shared per-group window, synchronous per-frame `Sync` flush with stripped
`00 00 ff ff` tail, `window_bits = 9` bound checks, bounded 1-byte zip-bomb probe,
`StreamEnd` rejection on final blocks, `reset`, `total_in`/`total_out`) plus general
zlib/gzip callers:
- `Format`: `Raw`, `Zlib`, `Gzip` (replaces boolean `zlib_header` flags).
- `Level` (`0..=9`, validated once at construction with `Error::Range`; constants `NONE`,
  `FAST`, `DEFAULT` = 6, `BEST` = 9) and `WindowBits` (`9..=15`, validated once with
  `Error::Range`; `DEFAULT` = 15, avoiding zlib's silent 8 -> 9 coercion).
- `EncoderConfig` (`format`, `level`, `window_bits`) and `DecoderConfig` (`format`,
  `window_bits`) with `new(Format)` and builder setters.
- `CompressFlush` (`None`, `Partial`, `Sync`, `Full`, `Finish`) and `DecompressFlush`
  (`None`, `Sync`, `Finish`) so invalid inflate flush modes are unrepresentable.
- `Status` (`Ok`, `BufError`, `StreamEnd`) and `Step { status, consumed, produced }`.
- `Error`: `Range`, `NotInitialized`, `Data`, `Stream`, `NeedsDictionary(u32)`,
  `Load(String)` — identical variants across all backends.
- `Encoder` / `Decoder`:
  - `new(config) -> Result<Self, Error>` (synchronous; fails only with `NotInitialized`
    on web before `init` completes).
  - `compress(&mut self, input: &[u8], output: &mut [u8], flush: CompressFlush) -> Result<Step, Error>`
    and `decompress(&mut self, input: &[u8], output: &mut [u8], flush: DecompressFlush) -> Result<Step, Error>`
    (both synchronous).
  - `reset(&mut self)`, `total_in(&self) -> u64`, `total_out(&self) -> u64`.
  - Dropping a handle releases its native or WASM stream (no `close()`).
- Output slice contract: `output[..step.produced]` is bit-exact across all backends;
  bytes in `output[step.produced..]` are unspecified, so the web backend never copies
  uninitialized `output` into WASM and never depends on `zlib-rs`'s scratch bytes past
  `produced`. Even on `Err`, `total_in()` and `total_out()` advance identically to
  native `zlib-rs`.

**Standalone WASM core and async initialization.**
- `web/zlib/wasm/` (its own workspace and `Cargo.lock` pinning `zlib-rs`) builds a
  `#![no_std]` + `alloc` `wasm32-unknown-unknown` `cdylib` (`zlib-rs` with
  `default-features = false, features = ["rust-allocator"]`, `panic = "abort"`,
  `lto = true`). It has **zero host imports** — no WASI, no `rust2-ffi`, and no
  `@rust2/std` — and exports `memory`, `alloc`/`dealloc`, `abi_version`,
  `zlib_rs_version_ptr`/`len`, and flat C-ABI deflate/inflate entry points.
- The browser backend calls it using only standard `#[wasm_bindgen]` global imports
  (`WebAssembly`, `Uint8Array`, `ArrayBuffer`, `DataView`, `atob`, structural `Exports`)
  plus `js_sys::Promise` / `wasm_bindgen_futures::JsFuture` — no `module =`,
  `raw_module =`, or `inline_js =` (which `rust2-ts` refuses).
- Firefox and Safari reject synchronous main-thread `new WebAssembly.Module(bytes)` over
  4 KiB with `RangeError`, and `zlib-rs` WASM is ~60–120 KiB. Therefore `pub async fn init`
  must be awaited once on the web (idempotent; a no-op returning `Ok(())` on native and
  WASI), after which every `Encoder`/`Decoder` call is synchronous.
- Rejected build mechanisms: committing compiled `.wasm` or base64 blobs to git
  ([CONTRIBUTING.md](/CONTRIBUTING.md) forbids committed binaries), and compiling
  `web/zlib/wasm` inside `build.rs` (breaks offline/sandboxed crates.io builds, lacks
  target stdlibs on arbitrary hosts, and fights Cargo locks and `vango`/`mbx`).

**Differential verification.** Unlike WebCodecs, `WebAssembly` globals exist in both
Node and browsers, so the merge gate (`just ci`) runs all three builds — native `zlib-rs`,
`wasm-bindgen` in Node, and `rust2-ts` in Node — plus TS snapshot and strict `tsc`,
while nightly Chromium (`nix develop .#bench`) verifies main-thread browser execution.

## Waiting

- Maintainer: should the zlib API be a sibling crate `rust2-zlib` or a module inside `rust2-web`? `moq-net` is a transport/model crate with no media dependencies, `rust2-web` is gated on `dom-boundary-bench` and planned to graduate into `web-rs` as `web-codecs` 0.4 (`quest/m4/web-types/README.md`), and `web-types` already states that APIs beyond WebCodecs become sibling crates on graduation.
  - Sibling crate `rust2-zlib` at `web/zlib/` (Recommended) - zero `kodecs`/`kio`/WebCodecs dependencies for `moq-net`, no Cargo feature flags on `rust2-web`, unblocked by `web-types` and `kodecs` issues, and graduates cleanly as its own crate without splitting `web-codecs` later.
  - Module `rust2_web::zlib` inside `rust2-web` at `web/` - shares one crate and `web/harness/` while incubating in `rust2`, at the cost of feature-gating `rust2-web` (or pulling media codecs into `moq-net`), coupling to `web-types/types.md`, and splitting out before `web-codecs` 0.4 graduates.
- Maintainer: on `wasm32-unknown-unknown`, should the crate embed the compiled `zlib-rs` WASM bytes (zero-arg `init().await`) or require callers to pass an external `.wasm` asset (`init_bytes`/`init_streaming`)? Neither commits binaries to git (`web/zlib/wasm/` builds on `release` in `std.yml` and via a local prebuild in `just ci`).
  - Embed via a published companion crates.io data crate `rust2-zlib-wasm` (Recommended) - base64 `&'static str` constant (lowering as a single JS string literal in `rust2-ts`, avoiding `consts.rs`'s `Uint8Array.of` call-stack limit on large byte slices) pinned `=X.Y.Z` by `rust2-zlib`, so `zlib::init().await` works with zero arguments, zero npm package, zero bundler config, and zero version skew on both `wasm-bindgen` and `rust2-ts`; trades ~30 KiB Brotli inline bundle size and no streaming HTTP fetch.
  - Load an external `.wasm` asset at runtime from a standalone `@rust2/zlib-wasm` npm package (no `@rust2/std`) - keeps crates.io tarballs pure source and enables `WebAssembly.instantiateStreaming(fetch(...))`, at the cost of requiring every browser app (both `wasm-bindgen` and `rust2-ts`) to install/host the `.wasm` asset and wire it into `init(source)`.

## Related

- [Rust-native web types](/quest/m4/web-types/README.md) - shared `rust2-web` pattern for native and browser backends
- [Model translation](/quest/m4/ts-model/README.md) - consumes this crate once `moq-net` switches from `flate2`
- [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) - cross-repo migration of `moq-net`'s DEFLATE framing
