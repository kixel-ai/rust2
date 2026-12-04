# [M] Harden rust2-ffi runtime traps for agent callers

## Goal

Fix three high-impact runtime traps in `rust2-ffi` that break agent-driven workflows: report host-language method names (and debug-mode conflicting borrow-holder provenance) in `Status` errors instead of raw C symbol names, support multiple Node environments (`worker_threads`, Vitest, Jest) without throwing, and make `&'static str` / `&'static [u8]` interning explicit at conversion through `std.StaticStr` / `std.StaticBytes` wrappers so permanent allocation is visible to callers while keeping calls infallible.

Non-goals: refusing `&'static str` / `&'static [u8]` parameters at export or capping interning inside generated calls (which would make infallible Rust signatures like `Name::borrowed` fail dynamically), supporting Electron V8 sandbox external-buffer restrictions if Node-API cannot, or replacing `std::process::abort()` on Rust panics.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ harden these three agent-caller runtime traps in `m1` after [ffi-acting-thread-race](/quest/m0/ffi-acting-thread-race.md) settles `node.rs` and `lib.rs` (rejected: leaving them as unscheduled issues).

- **Actionable `Status` diagnostics (`ffi/runtime/std/lib.rs` and language runtimes):**
  - Surface the host-language type and method name (not the raw C symbol `<prefix>_...`) when raising `CheckError` / `Status` exceptions across bindings.
  - Under debug/checked builds (or an opt-in diagnostic flag), record the acquiring call name/site on active borrows so `Status::Exclusive`, `Status::Borrowed`, and `Status::Outlived` identify which unclosed handle or active future holds the conflicting borrow.
- **Node `worker_threads` support (`ffi/runtime/std/node.rs`):**
  - Replace the process-global single-environment static guard (`node.rs` currently throws on a second Node environment) with per-environment `napi_set_instance_data` state so Node `worker_threads`, Vitest, and Jest worker pools load and unload bindings cleanly, and decommit or cap scratch memory instead of holding a permanent high-water mark across environments.
- **Explicit `&'static str` / `&'static [u8]` interning wrappers (`ffi/runtime/std/lib.rs`, `ffi/src/`):**
  - Today `rt::intern` / `rt::intern_bytes` deduplicate by content behind a global `Mutex<BTreeSet>`, growing without bound on distinct dynamic inputs while exposing the same parameter type as `&str` / `&[u8]`. Keep exporting `&'static str` / `&'static [u8]` (preserving `ffi/fixtures/api/src/lib.rs:1207`) and never fail inside a bound call with a process-wide cap. Instead, expose explicit `std.StaticStr` / `std.StaticBytes` wrappers (matching [AGENTS.md](/AGENTS.md)'s check-once explicit conversion rule) so callers explicitly intern once at construction, see the permanent allocation at the conversion site, and reuse the constructed static values across infallible Rust calls. Treat switching existing `&'static str`/`&'static [u8]` binding signatures (such as `RustlsPkiTypesCertificateDer.fromSlice(Uint8List)` in Dart) to `StaticStr`/`StaticBytes` as a versioned breaking binding change and make `--baseline` detect the signature change against pre-wrapper baselines.
- Cover each with regression tests (multi-worker Node test, diagnostic message assertion, and `&'static` interning behavior test).

## Required

- [Fix Node/Dart ACTING thread-ID race, JSI foreign-thread execution, and Dart teardown deadlock](/quest/m0/ffi-acting-thread-race.md) - settles `node.rs` and `lib.rs` concurrency first
