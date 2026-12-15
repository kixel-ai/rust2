# [S] Pass validated std.Str as trusted UTF-8 on private Web WASM exports

## Goal

Skip redundant Rust `str::from_utf8` re-validation for `std.Str` inputs on private `rust2-wasm` exports (which no external C caller can reach) and decode `toString()`/`debug()` trait returns directly from linear memory without allocating and discarding an intermediate `std.Str` wrapper, with zero extra C symbols and full differential verification across Node, Chromium, and Firefox.

Non-goals: adding unchecked-UTF-8 entry symbols to public C/C++/Swift/Go archives, or turning `std.Str` into a disposable Rust handle.

## Plan

Decided 2026-12-14 (maintainer, `/quest-plan` in `rust2`):
- ✅ **Trusted UTF-8 in private Web WASM exports (and direct-Rust Python/Kotlin/Node), keeping `from_utf8` on public C/C++/Swift/Go:** Web WASM exports live inside a private `WebAssembly.Instance` invoked solely by the generated JS runtime over `#utf8`-validated `std.Str`, so skipping Rust `from_utf8` is sound with zero extra C symbols, whereas public C/C++/Swift/Go keep `from_utf8` to remain safe against arbitrary C callers (rejected: emitting extra unchecked-UTF-8 C symbols for C++/Swift/Go; making `std.Str` a disposable Rust handle).

Implementation:
- In `rust2-wasm` (`ffi/wasm/`, `ffi/c/src/glue.rs` `#[cfg(feature = "web")]` path), accept `std.Str`'s validated `#utf8: Uint8Array` bytes via `Buf::text()` / trusted UTF-8 on private WASM exports so Rust does not re-scan UTF-8 on every call (while preserving full validation on any untrusted/raw entry point).
- In `toString()` and `debug()` trait calls (`ffi/js/src/lib.rs:3547-3548`), decode UTF-8 directly from WASM linear memory via `TextDecoder` instead of calling `rt.str(p).toString()` (which allocates a `Uint8Array` copy + `std.Str` object only to discard both immediately).
- Verify with differential tests (including invalid UTF-8 / lone surrogate rejection at `std.str(...)` construction) and `bench/ffi` measurements on Node, Chromium, and Firefox.

## Required

- [Move rust2-ffi umbrella CLI and integration tests to stable](/quest/m1/ffi-split/stable-umbrella.md) - moves `rust2-ffi` and `ffi/tests` to stable before changing `rust2-wasm` glue
- [TypeScript 7.0 core Ref/RefMut and ReadonlyBytes surface](/quest/m1/ffi-native-surfaces/ts.md) - migrates `rust2-wasm` onto `std_ref` first
