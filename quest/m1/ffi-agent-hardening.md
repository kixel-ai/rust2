# [M] Harden rust2-ffi runtime traps for agent callers

## Goal

Fix three high-impact runtime traps in `rust2-ffi` that break agent-driven workflows: report host-language method names (and debug-mode conflicting borrow-holder provenance) in `Status` errors instead of raw C symbol names, support multiple Node environments (`worker_threads`, Vitest, Jest) without throwing, and eliminate silent unbounded memory leaks from `rt::intern` / `rt::intern_bytes` on `&'static str` / `&'static [u8]` parameters.

Non-goals: supporting Electron V8 sandbox external-buffer restrictions if Node-API cannot, or replacing `std::process::abort()` on Rust panics (which [AGENTS.md](/AGENTS.md) requires).

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ harden these three agent-caller runtime traps in `m1` after [ffi-acting-thread-race](/quest/m0/ffi-acting-thread-race.md) settles `node.rs` and `lib.rs` (rejected: leaving them as unscheduled issues).

- **Actionable `Status` diagnostics (`ffi/runtime/std/lib.rs` and language runtimes):**
  - Surface the host-language type and method name (not the raw C symbol `<prefix>_...`) when raising `CheckError` / `Status` exceptions across bindings.
  - Under debug/checked builds (or an opt-in diagnostic flag), record the acquiring call name/site on active borrows so `Status::Exclusive`, `Status::Borrowed`, and `Status::Outlived` identify which unclosed handle or active future holds the conflicting borrow.
- **Node `worker_threads` support (`ffi/runtime/std/node.rs`):**
  - Replace the process-global single-environment static guard (`node.rs` currently throws on a second Node environment) with per-environment `napi_set_instance_data` state so Node `worker_threads`, Vitest, and Jest worker pools load and unload bindings cleanly, and decommit or cap scratch memory instead of holding a permanent high-water mark across environments.
- **Stop silent `&'static str` / `&'static [u8]` leaks (`ffi/runtime/std/lib.rs`, `ffi/src/collect.rs`):**
  - Stop silently `Box::leak`ing arbitrary dynamic inputs in `rt::intern` / `rt::intern_bytes`: refuse `&'static str` / `&'static [u8]` parameters at export with a clear span and `help:` note (preferring `&str` / `String` / `Bytes`), or expose an explicit static/interned wrapper type so callers never leak unbounded memory silently in loops.
- Cover each with regression tests (multi-worker Node test, diagnostic message assertion, and `&'static` refusal/wrapper test).

## Required

- [Fix Node/Dart ACTING thread-ID race, JSI foreign-thread execution, and Dart teardown deadlock](/quest/m0/ffi-acting-thread-race.md) - settles `node.rs` and `lib.rs` concurrency first
