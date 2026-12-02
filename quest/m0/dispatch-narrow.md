# [S] Narrow dispatch for benchmark docs and private driver binaries

## Goal

`sh/dispatch.sh` stops triggering unrelated merge-queue and local CI modules on edits under `bench/generation/` or edits private to `driver/lean/` and `driver/pub/`, while keeping `sh/coverage.py` green for `ffi` and `ts`.

Non-goal: weakening `sh/coverage.py`'s rule that every path read during a cold module run must select that module.

## Plan

Two unrelated gaps in `sh/dispatch.sh` trigger unnecessary builds today:

1. `sh/dispatch.sh` lists `bench/(build|ffi)/` in `lints` but omits `bench/generation/`, so edits to `bench/generation/README.md` or its manual benchmark scripts fall through to `shared` and run every module (`lint quest sh release kla driver ffi ts`). Add `generation` (or `bench/` after checking `sh/coverage.py` confirms no module reads under `bench/`) to `lints`.
2. `sh/dispatch.sh` includes all of `driver/` in `scope[ffi]` and `scope[ts]`, so edits private to `driver/lean/` or `driver/pub/` run both `ffi` and `ts` in `just ci` and the merge queue, even though `ffi/Cargo.toml` and `ts/Cargo.toml` depend only on `rust2-driver` (`../driver`) and `../driver/rpath.rs`.

Workspace-read constraint: `driver/Cargo.toml` defines `[workspace] members = ["lean", "pub"]`. When `ffi` or `ts` resolves `rust2-driver = { path = "../driver" }`, Cargo reads the workspace's member manifests and probes member entrypoints, so a naive `except[ffi]`/`except[ts]` on `^driver/(lean|pub)/` will fail Nightly's `Dispatch coverage (ffi)` and `Dispatch coverage (ts)` jobs. Run `sh/coverage.py ffi ts` locally and either decouple `rust2-driver` from the `lean`/`pub` Cargo workspace so Cargo never inspects `driver/lean/` or `driver/pub/` during `ffi`/`ts` builds, or restrict the exclusion strictly to paths Cargo never reads.

Update `sh/dispatch.test.py` for both cases and coordinate with [coverage-ffi-release](/quest/m0/nightly-green/coverage-ffi-release.md), which also edits `sh/dispatch.sh`.

## Closes

- [#1197](https://github.com/kixel-ai/rust2/issues/1197)
- [#1198](https://github.com/kixel-ai/rust2/issues/1198)

## Related

- [Keep ffi's cold build inside its dispatch scope](/quest/m0/nightly-green/coverage-ffi-release.md) - also edits `sh/dispatch.sh` and enforces `sh/coverage.py`'s read invariant
