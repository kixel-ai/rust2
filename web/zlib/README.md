# rust2-zlib

Synchronous raw DEFLATE and zlib streams for Rust, WASI and browsers.
Choose `Format::Raw` or `Format::Zlib` in `EncoderConfig::new` and
`DecoderConfig::new`. Advance input by `Step::consumed` and read only the
first `Step::produced` output bytes. A failed call can advance both totals.
Reset starts a new stream with the same configuration.

Native targets and WASI call zlib-rs directly. Browser targets compile the
embedded standalone module once per thread on first use. The page must
permit WebAssembly compilation.
Streams are Send and Sync on native and single-threaded WASM targets.
With WASM atomics enabled, browser handles stay on their creating thread.

From the repository root, generate the ignored asset and compare native
Rust, wasm-bindgen and translated TypeScript in Node with

```sh
nix develop --command quest gate just ts test --test fixtures -- --exact zlib
```

Run both browser builds on Chromium's main thread with

```sh
nix develop .#bench --command quest gate just ts test --profile nightly --run-ignored only --test fixtures -- --exact zlib_chromium
```
