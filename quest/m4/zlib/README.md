# Rust-native zlib crate with native and WASM browser backends

## Goal

Give safe Rust an idiomatic, streaming DEFLATE/zlib compression API following the
[rust2-web](/quest/m4/web-types/README.md) pattern: no `JsValue`, no JS-shaped calls,
no environment variables, and no translator config. On native targets (including WASI
and `rust2-wasm`), it runs `zlib-rs` directly. On browser targets
(`wasm32-unknown-unknown`), it calls a standalone `zlib-rs` WASM module behind its own
`#[wasm_bindgen]` global imports so both `wasm-bindgen` and
[rust2-ts](/nightly/ts/README.md) execute the exact same safe Rust code and match native
`zlib-rs` byte-for-byte at the pinned `zlib-rs` version.

Non-goals:
- Using the browser's `CompressionStream`/`DecompressionStream` as the web backend
  (async-only, no synchronous per-frame sync flush, and incompatible with `moq-net`'s
  synchronous group framing).
- Shipping a plain `zlib-rs` wrapper crate (its `unsafe` internals cannot translate
  through `rust2-ts`).
- Shipping `zlib-rs`'s WASM as a `rust2-ts`-only npm package for stock `flate2`
  ([PR #1764](https://github.com/kixel-ai/rust2/pull/1764), parked as a draft and to be
  closed once this plan lands).
- Gzip framing (`Format::Gzip`): `moq-net` uses raw DEFLATE only, and `zlib-rs` writes
  host-specific `OS_CODE` into gzip header byte 9 (3 on Linux/wasm32, 10 on Windows, 19
  on macOS), breaking cross-OS byte-exactness; defer until a consumer needs gzip and
  canonicalizes byte 9.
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
  over `zlib-rs` directly (`default-features = false, features = ["std"]`, which implies
  `rust-allocator`), with zero `flate2` dependency and zero nested WASM overhead.
- Backend dependencies are target-gated so native builds never pull in `wasm-bindgen`
  and browser builds never pull in `zlib-rs`'s Rust source.

**Streaming API (short module-scoped names).** Covers every requirement of `moq-net`'s
`draft-lcurley-moq-flate` framing (`rs/moq-net/src/model/flate.rs` and `test.rs`: raw
DEFLATE, shared per-group window, synchronous per-frame `Sync` flush with stripped
`00 00 ff ff` tail, `window_bits = 9` bound checks, bounded 1-byte zip-bomb probe,
`StreamEnd` rejection on final blocks, `reset`, `total_in`/`total_out`) plus general
zlib callers:
- `Format` (`#[non_exhaustive]`): `Raw`, `Zlib` (replaces boolean `zlib_header` flags;
  leaves room for `Gzip` later if a consumer needs it).
- `Level` (`0..=9`, validated once at construction with `Error::Range`; constants `NONE`,
  `FAST`, `DEFAULT` = 6, `BEST` = 9) and `WindowBits` (`9..=15`, validated once with
  `Error::Range`; `DEFAULT` = 15, avoiding zlib's silent 8 -> 9 coercion).
- `EncoderConfig` (`format`, `level`, `window_bits`) and `DecoderConfig` (`format`,
  `window_bits`) with `new(Format)` and builder setters.
- `CompressFlush` (`None`, `Partial`, `Sync`, `Full`, `Finish`) and `DecompressFlush`
  (`None`, `Sync`, `Finish`) so invalid inflate flush modes are unrepresentable.
- `Status` (`Ok`, `BufError`, `StreamEnd`) and `Step { status, consumed, produced }`.
- `Error`: `Range`, `Data`, `Stream`, `NeedsDictionary(u32)` — identical variants across
  all backends. (Only if the maintainer picks the external-asset load option below does
  the API add `pub async fn init(source)`, `Error::NotInitialized`, and `Error::Load(String)`.)
- `Encoder` / `Decoder`:
  - `new(config) -> Self` (synchronous and infallible under the recommended embedded
    design, because `Level` and `WindowBits` are validated at construction and the
    embedded WASM module instantiates lazily on first use).
  - `compress(&mut self, input: &[u8], output: &mut [u8], flush: CompressFlush) -> Result<Step, Error>`
    and `decompress(&mut self, input: &[u8], output: &mut [u8], flush: DecompressFlush) -> Result<Step, Error>`
    (both synchronous).
  - `reset(&mut self)` (preserving configured `format` and `window_bits` on both backends),
    `total_in(&self) -> u64`, `total_out(&self) -> u64`.
  - Dropping a handle releases its native or WASM stream (no `close()`).
- Output slice contract: `output[..step.produced]` is bit-exact across all backends when
  running the same `zlib-rs` version (verified in `rust2`'s lockfile); bytes in
  `output[step.produced..]` are unspecified, so the web backend never copies
  uninitialized `output` into WASM and never depends on `zlib-rs`'s scratch bytes past
  `produced`. Even on `Err`, `total_in()` and `total_out()` advance identically to
  native `zlib-rs`.

**Standalone WASM core and browser instantiation.**
- `web/zlib/wasm/` (its own workspace and `Cargo.lock` pinning `zlib-rs`) builds a
  `#![no_std]` + `alloc` `wasm32-unknown-unknown` `cdylib` (`zlib-rs` with
  `default-features = false, features = ["rust-allocator"]`, `panic = "abort"`,
  `lto = true`). It has **zero host imports** — no WASI, no `rust2-ffi`, and no
  `@rust2/std` — and exports `memory`, `alloc`/`dealloc`, `abi_version`,
  `zlib_rs_version_ptr`/`len`, and flat C-ABI deflate/inflate entry points.
- The browser backend calls it using only standard `#[wasm_bindgen]` global imports
  (`WebAssembly.Module`, `WebAssembly.Instance`, `WebAssembly.Memory`, `Uint8Array`,
  `ArrayBuffer`, `DataView`, `atob`, structural `Exports`) — no `module =`,
  `raw_module =`, or `inline_js =` (which `rust2-ts` refuses).
- Synchronous main-thread compilation: Chromium/V8 raised its main-thread
  `new WebAssembly.Module(bytes)` limit from 4 KiB to 8 MiB in Chrome 115+, while
  Firefox (SpiderMonkey), Safari (WebKit), Node, Deno, and Bun allow synchronous
  compilation of a ~60–120 KiB module on the main thread. Under the recommended embedded
  option, the browser backend lazily compiles and instantiates the embedded module once
  inside a `OnceCell` on first `Encoder::new`/`Decoder::new`, avoiding `async fn init()`,
  `js-sys::Promise`, `wasm-bindgen-futures`, and browser-only startup plumbing in `moq-net`.
- Rejected build mechanisms: committing compiled `.wasm` or base64 blobs to git
  ([CONTRIBUTING.md](/CONTRIBUTING.md) forbids committed binaries), and compiling
  `web/zlib/wasm` inside `build.rs` (breaks offline/sandboxed crates.io builds, lacks
  target stdlibs on arbitrary hosts, and fights Cargo locks and `vango`/`mbx`).

**Differential verification.** Unlike WebCodecs, `WebAssembly` globals exist in both
Node and browsers, so the merge gate (`just ci`) runs all three builds — native `zlib-rs`,
`wasm-bindgen` in Node, and `rust2-ts` in Node — plus TS snapshot and strict `tsc`,
while nightly Chromium (`nix develop .#bench`) verifies real browser main-thread
instantiation and execution.

## Waiting

- Maintainer: should the zlib API be a sibling crate `rust2-zlib` or a module inside `rust2-web`? `moq-net` is a transport/model crate with no media dependencies, `rust2-web` is gated on `dom-boundary-bench` and planned to graduate into `web-rs` as `web-codecs` 0.4 (`quest/m4/web-types/README.md`), and `web-types` already states that APIs beyond WebCodecs become sibling crates on graduation.
  - Sibling crate `rust2-zlib` at `web/zlib/` (Recommended) - zero `kodecs`/`kio`/WebCodecs dependencies for `moq-net`, no Cargo feature flags on `rust2-web`, unblocked by `web-types` and `kodecs` issues, and graduates cleanly as its own crate without splitting `web-codecs` later.
  - Module `rust2_web::zlib` inside `rust2-web` at `web/` - shares one crate and `web/harness/` while incubating in `rust2`, at the cost of feature-gating `rust2-web` (or pulling media codecs into `moq-net`), inheriting `web-types`' `Required` on `dom-boundary-bench` and `web-types/types.md`, and splitting out before `web-codecs` 0.4 graduates.
- Maintainer: on `wasm32-unknown-unknown`, should `rust2-zlib` embed the compiled `zlib-rs` WASM bytes directly (lazy synchronous instantiation, identical sync API on native and web) or require callers to fetch and pass an external `.wasm` asset (`pub async fn init(source)`)? Neither commits binaries to git (`web/zlib/wasm/` builds on `release` in `std.yml` and via a local prebuild in `just ci`).
  - Embed a generated `cfg`-gated base64 file directly into `rust2-zlib`'s published `.crate` tarball (Recommended) - base64 `&'static str` (`src/web/zlib.wasm.b64`, gitignored locally, generated into the checkout by `xtask`/fixture prebuild for `wasm32-unknown-unknown` builds and packed into the `.crate` tarball on `release`) lowers to one JS string literal in `rust2-ts` (avoiding `consts.rs`'s `Uint8Array.of` call-stack limit) and instantiates synchronously on first use via `OnceCell`; native and browser APIs stay 100% identical with zero `init().await`, zero second crate, zero npm package, zero bundler config, and zero version skew. Trades ~30–40 KiB Brotli inline size and no HTTP streaming fetch.
  - Load an external `.wasm` asset at runtime from a standalone `@rust2/zlib-wasm` npm package (no `@rust2/std`) - keeps crates.io tarballs pure source and enables `WebAssembly.instantiateStreaming(fetch(...))`, at the cost of adding `pub async fn init(source)`, `Error::NotInitialized`, `Error::Load`, and requiring every browser consumer (including `moq-net` browser entry points) to install/host the `.wasm` asset and wire it into `init`.

## Related

- [Rust-native web types](/quest/m4/web-types/README.md) - shared `rust2-web` pattern for native and browser backends
- [Model translation](/quest/m4/ts-model/README.md) - consumes this crate once `moq-net` switches from `flate2`
- [moq-dev/moq#11623](https://github.com/moq-dev/moq/issues/11623) - cross-repo migration of `moq-net`'s DEFLATE framing
