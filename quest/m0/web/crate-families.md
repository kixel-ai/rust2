# [M] Multi-crate npm package families over one shared .wasm in rust2-wasm

## Goal

Extend `rust2-ffi`'s crate-family export and packaging (`ffi/README.md#crate-families`, currently Swift, Kotlin, and Python) to `rust2-wasm` (`ffi/wasm/`, `ffi/js/`, `ffi/release/package.py`) so a multi-crate Rust facade emits one shared `.wasm` runtime package plus thin per-crate npm/TypeScript packages (e.g. `@moq/net`, `@moq/hang`, `@moq/json`, `@moq/msf`, `@moq/e2ee`, `@moq/auth`, `@moq/stats`) sharing one linear memory, one `load()`/`unload()` lifecycle, and one handle space with zero duplicate `.wasm` binaries and zero hand-maintained re-export shims.

Non-goals: dynamically linking multiple separate `.wasm` modules together, changing `@rust2/std`'s peer-dependency contract, or altering native Swift/Kotlin/Python crate-family layouts.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Extend `rust2-ffi` crate families to `web/`: one shared `.wasm` module with per-crate npm/TS entrypoints sharing one linear memory and handle space (rejected: one monolithic `@moq/wasm` npm package with hand-written re-export wrappers in `moq`; standalone `.wasm` per crate, which breaks zero-copy handle sharing across `@moq/net` <-> `@moq/hang` <-> `@moq/e2ee` and duplicates `std` + `moq-net`).

Implementation:
- **Per-crate JS/TS emission (`ffi/js/`, `ffi/wasm/`):**
  - Mirror Swift/Kotlin/Python's crate-family split in `ffi/js/` + `ffi/wasm/`: emit the shared core package owning `<prefix>.wasm`, `rt.ts`, `glue.ts`, `load()`, and `unload()`, plus per-crate entry packages (`web/packages/<crate>/`) whose generated modules import the shared runtime/glue package and sibling crate types so a handle returned by one crate package (e.g. `BroadcastConsumer` from `@moq/net`) passes directly into another (e.g. `@moq/hang` or `@moq/e2ee`) with zero serialization and full TypeScript nominal handle typing.
  - Preserve tree-shaking (`sideEffects: false`, one module per type, `.js` + `.d.ts` via `oxc`, `isolatedDeclarations` + `erasableSyntaxOnly`) across all sibling packages.
- **Packaging (`ffi/release/package.py`):**
  - Pack the shared `.wasm` core package and each sibling crate npm tarball with exact peer/dependency pins onto the shared core package and `@rust2/std`, keeping `package.py web` and `just standin-web-package` working end-to-end.
- **Verification:**
  - Add a multi-crate fixture family test that packs all generated npm tarballs, installs them into a clean consumer project, type-checks with strict `tsc` (`isolatedDeclarations` + `erasableSyntaxOnly`), and executes cross-crate handle passing and `unload()` across Node, Deno, Bun, and headless Chromium and Firefox.

## Related

- [End-to-end moq browser integration gate on rust2-wasm](/quest/m0/web/moq-browser.md) - exercises the `moq` crate family in browsers
- [Check shipped Web and Node declarations](https://github.com/kixel-ai/rust2/pull/1992) - declaration drift checks that cover emitted `web/` packages
