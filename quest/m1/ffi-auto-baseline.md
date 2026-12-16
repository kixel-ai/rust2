# [S] Auto-check adjacent api.json baseline in rust2-ffi --out

## Goal

Make `rust2-ffi --out <dir>` automatically check `<manifest-dir>/api.json` as the API compatibility baseline whenever that file exists beside the package's `Cargo.toml` (opt-out via `--no-baseline`, while explicit `--baseline <file>` overrides the path for CI workflows such as `bindings.yml`), closing the gap between committed baselines and configless defaults.

Non-goals: failing when no `<manifest-dir>/api.json` exists (first exports and fixtures without a committed baseline continue to succeed), changing `bindings.yml`'s explicit `--baseline previous/baseline/api.json`, or modifying `--census`/`--api` (which do not accept baselines).

## Plan

Decided 2026-12-15 (maintainer, `/quest-plan` opt-in audit): ✅ auto-check `<manifest-dir>/api.json` when present during `rust2-ffi --out`, with opt-out `--no-baseline` and explicit `--baseline <file>` override (rejected: keeping `--baseline` strictly opt-in).

- **CLI (`ffi/cli/src/cli.rs`):**
  - Add `--no-baseline` (mutually exclusive with `--baseline <file>`, and rejected with `--census`/`--api` just as `--baseline` is).
  - During `rust2-ffi --out <dir>`, when neither `--baseline` nor `--no-baseline` is passed, look for `api.json` beside the package manifest (`original.with_file_name(rust2_ir::API_FILE)`). If it exists and is not the same file as `<dir>/api.json` (preserving the existing `same_file` guard if someone passes `--out` equal to the manifest directory, where it should either error loudly or skip only if clearly documented — follow the existing `same_file` rule by failing loudly if `--out` would overwrite a committed `<manifest-dir>/api.json` unless `--no-baseline` is passed), check compatibility against it automatically.
  - Keep explicit `--baseline <file>` overriding auto-discovery so `.github/workflows/bindings.yml` and cross-directory baseline checks work unchanged.
- **Docs & tests (`ffi/README.md`, `ffi/tests/`):**
  - Update `USAGE` in [ffi/cli/src/cli.rs](/ffi/cli/src/cli.rs) and [ffi/README.md](/ffi/README.md) to document committing `api.json` beside the package's `Cargo.toml` (replacing the workspace-ambiguous "beside `Cargo.lock`" wording), automatic discovery, and `--no-baseline`.
  - Add CLI tests verifying: breaking change fails automatically when `<manifest-dir>/api.json` exists with no `--baseline` flag; `--no-baseline` bypasses it; explicit `--baseline <other>` overrides it; absence of `<manifest-dir>/api.json` succeeds normally; and `--baseline` + `--no-baseline` together is a usage error.

## Related

- [Catch generated signature breaks and enum additions in rust2-ffi --baseline](/quest/m1/ffi-baseline-signatures.md) - strengthens what baseline comparison checks
