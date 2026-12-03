# [S] Cache cold rust2-ts dependencies once mbx supports its MIR flags

## Goal

Route `rust2-ts` dependency compiles through mbx once mbx models `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers`, preserving the configured wasm sysroot identity and translator callback on the selected root with identical generated output and source maps.

## Plan

Split out of [#1232](https://github.com/kixel-ai/rust2/pull/1232#issuecomment-7353837570) (culprit/origin PR for Lean-only mbx dep reuse): the workspace-wrapper candidate hit 0 cache hits and 94 bypasses on cold Linux `moq-net`, and the Windows stock browser census logged `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers` as bypass reasons.

1. Done 2026-12-03: posted [jdx/mr-boxington#1075](https://github.com/jdx/mr-boxington/discussions/1075) in Ideas, disclosing AI help, with a minimal reproduction: on mbx 1.31.0, a one-dependency crate built with `-Zub-checks=no` or `-Zmir-enable-passes=-RemoveStorageMarkers` bypasses as `unknown-flag` for every crate, while `-Zalways-encode-mir -Zinline-mir=no` caches. mbx 1.32.0 and `main` at `39cec46` still reject both in `parse_short` (`mbx-cache-rustc`).
2. Once mbx models and keys both flags, route `rust2-ts` dependency compiles through mbx while preserving the configured wasm sysroot identity and ensuring the selected library still runs the translator callback when the browser root makes it a path dependency.
3. Verify against an empty Cargo target on Linux (and the Windows route that logged the bypasses): record hits, bypass reasons, and wall/CPU time; compare generated output and source maps against uncached routing; and verify that changing a dependency body, flag value, or wasm sysroot invalidates affected artifacts.

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent files an upstream `jdx/mr-boxington` Discussion with measured repro, then waits for release (rejected: wait passively without filing a Discussion).

## Waiting

- jdx/mr-boxington: a release containing [jdx/mr-boxington#1076](https://github.com/jdx/mr-boxington/pull/1076), which models `-Zub-checks=<bool>` and keys `-Zmir-enable-passes=<list>` verbatim, as asked in [#1075](https://github.com/jdx/mr-boxington/discussions/1075). Check that the release notes list it and that `RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zub-checks=no -Zmir-enable-passes=-RemoveStorageMarkers' mbx explain build` on the repro reports no `unknown-flag` with the dev shell's rustc (upstream tested only a 1.101 beta), then bump the dev shell's mbx and resume at step 2.

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
