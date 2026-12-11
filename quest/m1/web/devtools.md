# [S] Chrome DevTools formatters, dev-mode leak attribution, and .rs source-map check

## Goal

Ship opt-in dev-mode diagnostics for `rust2`'s web targets: Chrome DevTools Custom Formatters (`installDevtoolsFormatters()` in `@rust2/std`) that render `std.Bytes`, `Opaque`, `Ref<T>`, `RefMut<T>`, `Handle`, and `std.Result` in readable Rust-like form, a dev-mode leak tracker in `ffi/runtime/rt.ts` that attributes un-disposed handles and lent `std.Bytes` to their JavaScript creation stack traces when finalized or hitting lent-bytes backpressure, and an automated test verifying `.rs` source-map resolution for `rust2-ts` output.

Non-goals: capturing `Error.stack` on allocations in production builds, shipping non-tree-shakable formatter code by default, or modifying browser DevTools extensions.

## Plan

Decided 2026-12-07 (maintainer, `/quest-plan` in `rust2`):

- ✅ Land DevTools Custom Formatters, dev-mode leak stack attribution, and `rust2-ts` `.rs` source-map verification in `m1` to remove the WASM debugging black box for web developers and agents (rejected: deferring to `m2`).

Implementation and verification:

- **DevTools Custom Formatters:** export an opt-in, tree-shakable `installDevtoolsFormatters()` helper from `@rust2/std` that registers a `window.devtoolsFormatters` entry rendering `std.Result` (`Ok(...)` / `Err(...)`), `std.Bytes` (byte length, lent vs copied state, hex/UTF-8 preview), `Opaque` (type tag and length), `Ref`/`RefMut` (referent type and validity), and `rt.Handle` (Rust type name, closed state, and optional `debug()` preview when safe).
- **Dev-mode leak attribution:** add an opt-in dev toggle (`setDebugTracking(true)` or similar in `rt.ts` and aligned with `rust2-ts`'s boundary `FinalizationRegistry` in [prune-std-and-boundary-ref](/quest/m1/ts-simplify/prune-std-and-boundary-ref.md)) that captures JS creation stacks on handle and lent `std.Bytes` allocation, logging the offending creation stack via `console.warn` when `FinalizationRegistry` reclaims an undisposed object and reporting the creation stacks of the **currently held lent `std.Bytes`** when `lends()` (`ffi/runtime/rt.ts:867-871`) falls back to copying past the 1/4 memory backpressure threshold; verify zero overhead when disabled.
- **`rust2-ts` source-map verification:** extend the existing `maps()` test in `ts/tests/fixtures.rs:245` (which already parses every emitted `.ts.map` with `oxc_sourcemap`) with concrete line and column mapping assertions back to `.rs` source coordinates (including across functions and panics). (This supersedes the 2026-11-18 audit decision that skipped source-map improvements.)

## Required

- [TypeScript 7.0 native surface](/quest/m1/ffi-native-surfaces/ts.md) - settles the `@rust2/std` wrapper shapes formatted by DevTools
