# [S] Seal @rust2/std Str UTF-8 invariants and skip throwaway Str decoding on Web

## Goal

Seal `@rust2/std`'s `Str` UTF-8 invariants on unreleased ABI 2 so user JS can neither forge unchecked `Str` instances (`strFromRust`) nor obtain a writable alias to a `Str`'s backing bytes (`strUtf8`), decode Web WASM `toString()`/`debug()` trait returns directly from linear memory without allocating a discardable `Str`, and enable trusted UTF-8 (`Buf::text`) on direct native Node-API (and on Web WASM only if raw instance exports `w` and writable `mem()` are also sealed from user JS; otherwise retain Rust `from_utf8` on Web WASM exports).

Non-goals: adding unchecked-UTF-8 entry symbols to public C/C++/Swift/Go archives, running `from_utf8_unchecked` on any entry point reachable from unsealed JS (`strFromRust`, mutable `strUtf8`, or publicly exported raw WASM `w`/`mem()`), or turning `std.Str` into a disposable Rust handle.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Soundness-first trusted UTF-8 on JS/TS (Web & Node), keeping `from_utf8` on public C/C++/Swift/Go:** trusted UTF-8 is permitted only when user JS cannot forge or mutate `Str` bytes or call raw unchecked entry points directly, while public C/C++/Swift/Go keep `from_utf8` to stay safe against arbitrary C callers (rejected: emitting extra unchecked-UTF-8 C symbols for C++/Swift/Go; making `std.Str` a disposable Rust handle).

Implementation:
- **Seal `@rust2/std` `Str` (`ffi/js/runtime/std.ts:691-701`, `ffi/release/std/web.d.ts`):**
  - Remove unchecked `strFromRust` and writable-alias `strUtf8` from `@rust2/std`'s public exports (unreleased ABI 2): either validate in any public constructor and return a defensive copy from any public byte getter, and hand internal read-only/copy-into-buffer helpers to generated bindings and the native Node-API addon through a non-public runtime bridge (not callable by user JS to mutate `#utf8` or forge a `Str`).
  - Once sealed, [node-native-api](/quest/m1/node-native-api.md) can soundly pass `std.Str` bytes through `Buf::text()` in native Node-API glue with no user-reachable raw entry point.
- **Web WASM (`ffi/wasm/`, `ffi/js/src/lib.rs:3547-3548`, `ffi/wasm/runtime/rt.ts:155-177`):**
  - In `toString()` and `debug()` trait calls (`ffi/js/src/lib.rs:3547-3548`), decode UTF-8 directly from WASM linear memory via `TextDecoder` instead of calling `rt.str(p).toString()` (which allocates a `Uint8Array` copy + `std.Str` object only to discard both immediately).
  - Keep Rust `str::from_utf8` on Web WASM exports unless raw `w` exports and writable `mem()` in `ffi/wasm/runtime/rt.ts:155-177` are also isolated from user JS (e.g., non-exported internal module / package `exports` boundary with no reachable raw export). If raw WASM exports remain reachable, keep `from_utf8` on Web WASM (matching [ffi-static-wrappers](/quest/m1/ffi-static-wrappers.md)).
- **Verification:**
  - Add negative tests proving user JS can no longer forge invalid UTF-8 `Str` via `strFromRust` or mutate a `Str`'s backing `Uint8Array` via `strUtf8`, plus differential tests and `bench/ffi` measurements on Node, Chromium, and Firefox.

## Required

- [Move rust2-ffi umbrella CLI and integration tests to stable](/quest/m1/ffi-split/stable-umbrella.md) - moves `rust2-ffi` and `ffi/tests` to stable before changing `@rust2/std` and `rust2-wasm`
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - lands ABI-2 `@rust2/std` surface first

## Related

- [Rewrite rust2-node as a direct native Node-API binding](/quest/m1/node-native-api.md) - relies on sealed `@rust2/std` `Str` invariants before passing `std.Str` through `Buf::text()`
- [Intern 'static strings and bytes explicitly through std.StaticStr and std.StaticBytes](/quest/m1/ffi-static-wrappers.md) - aligned on retaining Web `from_utf8` unless raw WASM entry points are sealed
