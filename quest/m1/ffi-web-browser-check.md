# [S] Load the packed web binding over HTTP in a real browser before publishing

## Goal

`bindings.yml`'s `web-consumer` job verifies that the packed web binding's Vite and webpack production bundles load and execute cleanly over HTTP (real `fetch()`, `WebAssembly.compileStreaming`, `application/wasm` MIME, and subdirectory URL resolution) in a headless browser before publishing to npm or JSR.

Non-goal: replacing the existing Node, Deno, and Bun consumer checks.

## Plan

`ffi/release/package.py`'s `consume_web()` (`:3881-3946`) builds Vite (`base: "./"`) and webpack (`target: ["web", "es2024"]`, `outputModule: true`) production bundles from the packed `.tgz`, then executes both under **Node**. Under Node, `import.meta.url` uses `file:`, so `rt.ts`'s `fetchUrl()` takes `node:fs/promises` + `WebAssembly.compile(bytes)` instead of `fetch(url)` + `WebAssembly.compileStreaming(Response)`. Neither browser URL resolution, HTTP MIME handling, nor running without `globalThis.process` is exercised on the packed bundles (and nightly `ffi/tests/browser.ts` shims `node:fs` to hand raw bytes to `api.ts`).

Guidance:

- Serve the packed Vite and webpack `dist/` outputs under a subdirectory path (e.g. `/sub/`) from a local HTTP server that returns `application/wasm` for `.wasm`, and run both in a headless browser in `consume_web()` / `bindings.yml`'s `web-consumer` job.
- Drive the browser cleanly on stock GitHub-hosted `ubuntu-24.04` runners (no Nix): prefer preinstalled `google-chrome` / Chromium via CDP rather than downloading a 300 MB browser binary on every consumer release.
- Exercise default `load()` with no `process` shim, restore standard Vite HTML/module loading (no Node-only `modulePreload: { polyfill: false }` workaround needed for the browser check), and include a negative check confirming a missing `.wasm` asset fails loudly with the requested URL.

## Closes

- [#1192](https://github.com/kixel-ai/rust2/issues/1192)

## Related

- [@rust2/std web package](https://github.com/kixel-ai/rust2/pull/1147) - also updates packed web bindings
