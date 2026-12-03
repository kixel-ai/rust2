# [S] Cache cold rust2-ts dependencies once mbx supports its MIR flags

## Goal

Route `rust2-ts` dependency compiles through mbx once mbx models `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers`, preserving the configured wasm sysroot identity and translator callback on the selected root with identical generated output and source maps.

## Plan

Split out of [#1232](https://github.com/kixel-ai/rust2/pull/1232#issuecomment-7353837570) (culprit/origin PR for Lean-only mbx dep reuse): the workspace-wrapper candidate hit 0 cache hits and 94 bypasses on cold Linux `moq-net`, and the Windows stock browser census logged `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers` as bypass reasons.

1. File an upstream [jdx/mr-boxington](https://github.com/jdx/mr-boxington) Discussion (disclosing AI help, matching [mbx-nix-store](/quest/m1/mbx-nix-store.md)) with the measured bypass reproduction from [#1213](https://github.com/kixel-ai/rust2/issues/1213) and [#1232](https://github.com/kixel-ai/rust2/pull/1232), then park this quest in `## Waiting` until mbx ships support and hosts upgrade.
2. Once mbx models and keys both flags, route `rust2-ts` dependency compiles through mbx while preserving the configured wasm sysroot identity and ensuring the selected library still runs the translator callback when the browser root makes it a path dependency.
3. Verify against an empty Cargo target on Linux (and the Windows route that logged the bypasses): record hits, bypass reasons, and wall/CPU time; compare generated output and source maps against uncached routing; and verify that changing a dependency body, flag value, or wasm sysroot invalidates affected artifacts.

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent files an upstream `jdx/mr-boxington` Discussion with measured repro, then waits for release (rejected: wait passively without filing a Discussion).

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
