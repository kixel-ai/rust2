# [S] Cache cold rust2-ts dependencies once mbx supports its MIR flags

## Goal

Route `rust2-ts` dependency compiles through mbx once mbx models `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers`, preserving the configured wasm sysroot identity and translator callback on the selected root with identical generated output and source maps.

## Plan

Split out of [#1232](https://github.com/kixel-ai/rust2/pull/1232#issuecomment-7353837570) (culprit/origin PR for Lean-only mbx dep reuse): the workspace-wrapper candidate hit 0 cache hits and 94 bypasses on cold Linux `moq-net`, and the Windows stock browser census logged `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers` as bypass reasons.

1. Done 2026-12-03: posted [jdx/mr-boxington#1075](https://github.com/jdx/mr-boxington/discussions/1075) in Ideas, disclosing AI help, with a minimal reproduction: on mbx 1.31.0, a one-dependency crate built with `-Zub-checks=no` or `-Zmir-enable-passes=-RemoveStorageMarkers` bypasses as `unknown-flag` for every crate, while `-Zalways-encode-mir -Zinline-mir=no` caches. mbx 1.32.0 and `main` at `39cec46` still reject both in `parse_short` (`mbx-cache-rustc`). Verified 2026-12-04 ([reply](https://github.com/jdx/mr-boxington/discussions/1075#discussioncomment-20142653)): the mbx 2.0.0 release binary with the dev shell's rustc 1.98.1 reports no `unknown-flag` on the repro, its second build into a fresh target hits 2 of 2 (also with `profile.toml`'s full flag set under `cargo check`), and changing either flag's value misses.
2. Route `rust2-ts` dependency compiles through mbx while preserving the configured wasm sysroot identity and ensuring the selected library still runs the translator callback when the browser root makes it a path dependency. Found 2026-12-09 on Windows with mbx 2.0.0 (moq-net at the pin, which takes the browser root for getrandom):
   - mbx 2.0's Cargo shim exports no `RUSTC_WRAPPER` to a program `cargo run` starts, and the driver's `cargo` is the toolchain's (`CARGO`), so today every translator's own cargo, Lean's [#1232](https://github.com/kixel-ai/rust2/pull/1232) route included, runs outside mbx; reaching it takes running that cargo through mbx's shim.
   - Under the shim, a preset `RUSTC_WRAPPER` (rust2-ts's `Wrap::All`) makes mbx defer the whole build. Forwarding each unselected, non-incremental compile from rust2-ts back to the session's `mbx-rustc` (with any `--sysroot` the job adds, which mbx keys literally for a Nix-store path) reaches mbx, but the deferred session records no predictions: two cold targets gave 0 lookups for 118 forwarded compiles, against 107 of 112 hits for the same `cargo check` without the wrapper.
   - mbx caches dependencies around a `RUSTC_WORKSPACE_WRAPPER` (`Wrap::Workspace`), but Cargo runs that wrapper only for workspace members (`ws.is_member`), and the browser root's path dependency on the package is not one, so the package compiles through mbx as a plain dependency and is never translated.
3. Verify against an empty Cargo target on Linux (and the Windows route that logged the bypasses): record hits, bypass reasons, and wall/CPU time; compare generated output and source maps against uncached routing; and verify that changing a dependency body, flag value, or wasm sysroot invalidates affected artifacts.

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent files an upstream `jdx/mr-boxington` Discussion with measured repro, then waits for release (rejected: wait passively without filing a Discussion).

## Waiting

- Maintainer: How should rust2-ts reach mbx 2.0's cache, given a preset `RUSTC_WRAPPER` disables its lookups and its supported `RUSTC_WORKSPACE_WRAPPER` route never runs the translator on the browser root's package (moq-net's case; see step 2)?
  - Ask mbx upstream (Recommended) - file a `jdx/mr-boxington` Discussion asking that a deferred wrapper's calls back into `mbx-rustc` still look up and record predictions (or for an explicit chaining protocol); rust2-ts then keeps `Wrap::All`, so the callback runs on any selected package, and forwards the rest, as the measured prototype does
  - Translate in direct calls - take `Wrap::Workspace` and translate the selected package when it reaches rust2-ts as a plain compile, relying on mbx bypassing that compile because it carries incremental state; works today but breaks silently into a hard error whenever mbx's incremental policy caches it (such as `CARGO_INCREMENTAL=0` or shared incremental in CI)
  - Members only - take `Wrap::Workspace` only when no browser root is needed and keep the root case uncached, which leaves moq-net, the first consumer, cold

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
