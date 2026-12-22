# [L] Port shared packaging checks and Web to rust2-pack

## Goal

Move the shared release checks and deterministic archive writer to `rust2-pack`, and distribute one locked tool artifact per runner OS and architecture. Keep Web packaging, its consumer, and staged helper migration as the remaining work in this quest after the core split.

## Plan

Settled 2026-12-22 (advisor, `/quest-review`): split the mixed core and Web implementation. This PR keeps the workflow tool distribution, `facts`, `release-pin`, `previous`, `changes`, `same`, `sizes`, and the deterministic archive writer. Web packaging, `consume-web`, shared Cargo build helpers, SBOM, reproducibility, and staged callbacks remain in this quest for a follow-up implementation. The split avoids landing an untested Web approximation while preserving the quest's required end state.

- Build the locked `rust2-pack` tool once per runner OS and architecture from the reusable workflow's own repository and SHA. Scope artifacts to each invocation, preserve executable permissions, and use the binary for the six shared checks while leaving std packaging and Web callers on Python until their ports land.
- Port the Python contract of the six shared checks, including versioned Go proxy metadata, unpacked archive sizes and native-library rows, release-note targets and binding renames, and byte-for-byte archive comparisons. Use a deterministic archive library that preserves Unix tar symlinks and emits valid ZIP metadata.
- Migrate the matching shared check and archive cases from `ffi/release/test_package.py` into `ffi/pack/`, while keeping Python tests green for callers that remain on Python.
- Follow up in this quest with Web packaging, `consume-web`, shared Cargo metadata and feature primitives, reproducible and linked builds, SBOM generation, staged `rust2-ffi` and `rust2-extract` handles, `xtask`, fixtures, dispatch, and their migrated contract tests. The staged regression must survive target-directory deletion or relinking.

## Closes

- [#2131](https://github.com/kixel-ai/rust2/issues/2131)
- [#2079](https://github.com/kixel-ai/rust2/issues/2079)
