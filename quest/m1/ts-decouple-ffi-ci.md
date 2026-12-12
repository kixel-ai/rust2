# [S] Decouple ts CI lane from ffi edits in sh/dispatch.sh

## Goal

Stop running the entire `ts` CI lane on every edit to `ffi/` by removing `ffi/(Cargo.toml|c/|ir/|src/|runtime/|std/|release/std.json)` from `scope[ts]` in `sh/dispatch.sh`, using a pinned prebuilt `zlib-rs` WASM fixture artifact for `nightly/ts/tests` on PRs while keeping live `rust2-ffi` -> `rust2-ts` interop verification in nightly and the `ffi` lane.

Non-goals: dropping `rust2-wasm` + `rust2-ts` interop coverage (it stays tested against the pinned artifact on every `ts` run and regenerated live on nightly/`ffi` boundary checks), or changing `rust2-ts`'s runtime behavior.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`):
- ✅ Break the `ffi -> ts` CI coupling in `sh/dispatch.sh:108-110` so `ffi` PRs stop paying a full `ts` test run solely to regenerate `nightly/ts`'s `zlib-rs` WASM fixture.

Implementation:
- Inspect how `nightly/ts/tests` currently builds `zlib-rs`'s WASM module via `rust2-ffi`, `rust2-c`, and `rust2-std` (triggered by `scope[ts]` in `sh/dispatch.sh:108-110`).
- Commit or fetch a deterministic, version-checked prebuilt `zlib-rs` WASM fixture bundle (`.wasm` + generated `.js`/`.d.ts`) used by `nightly/ts/tests` by default, with a dedicated `just` target / env toggle (e.g. `RUST2_TS_LIVE_FFI=1`) that regenerates it live from `rust2-ffi`.
- Remove the `ffi/` path patterns from `scope[ts]` in `sh/dispatch.sh` (keeping `nightly/(ts|driver|extract)/` and `step/`), and verify `sh/coverage.py` passes with zero unclaimed or misrouted paths.
- Keep live `rust2-ffi` regeneration of the `zlib-rs` fixture checked in the nightly workflow (and whenever `@rust2/std` ABI changes) so cross-tool boundary drift is caught automatically without taxing every `ffi/` PR.
- Verify with `sh/dispatch.sh` dry-runs that an `ffi/`-only diff triggers `ffi` (and `c`/`ir` as appropriate) without triggering `ts`, while a `nightly/ts/` diff still triggers `ts`.
