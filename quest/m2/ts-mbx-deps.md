# [S] Cache cold rust2-ts dependencies

## Goal

Serve `rust2-ts` dependency compiles from a shared build cache, preserving the configured wasm sysroot identity and translator callback on the selected root with identical generated output and source maps.

## Plan

Split out of [#1232](https://github.com/kixel-ai/rust2/pull/1232#issuecomment-7353837570) (culprit/origin PR for Lean-only mbx dep reuse): the workspace-wrapper candidate hit 0 cache hits and 94 bypasses on cold Linux `moq-net`, and the Windows stock browser census logged `-Zub-checks=no` and `-Zmir-enable-passes=-RemoveStorageMarkers` as bypass reasons.

1. Done 2026-12-03: posted [jdx/mr-boxington#1075](https://github.com/jdx/mr-boxington/discussions/1075) in Ideas, disclosing AI help, with a minimal reproduction: on mbx 1.31.0, a one-dependency crate built with `-Zub-checks=no` or `-Zmir-enable-passes=-RemoveStorageMarkers` bypasses as `unknown-flag` for every crate, while `-Zalways-encode-mir -Zinline-mir=no` caches. mbx 1.32.0 and `main` at `39cec46` still reject both in `parse_short` (`mbx-cache-rustc`). Verified 2026-12-04 ([reply](https://github.com/jdx/mr-boxington/discussions/1075#discussioncomment-20142653)): the mbx 2.0.0 release binary with the dev shell's rustc 1.98.1 reports no `unknown-flag` on the repro, its second build into a fresh target hits 2 of 2 (also with `profile.toml`'s full flag set under `cargo check`), and changing either flag's value misses.
2. Investigated 2026-12-09, no route found: route `rust2-ts` dependency compiles through mbx while preserving the configured wasm sysroot identity and ensuring the selected library still runs the translator callback when the browser root makes it a path dependency. Found 2026-12-09 on Windows with mbx 2.0.0 (moq-net at the pin, which takes the browser root for getrandom):
   - mbx 2.0's Cargo shim exports no `RUSTC_WRAPPER` to a program `cargo run` starts, and the driver runs the toolchain's cargo that `CARGO` names, so a translator started through `cargo run` (Lean's [#1232](https://github.com/kixel-ai/rust2/pull/1232) recipe) runs its cargo outside mbx; `ffi/justfile` avoids it by running the exporter with `CARGO` unset, and these measurements set `CARGO` to mbx's shim.
   - Under the shim, a preset `RUSTC_WRAPPER` (rust2-ts's `Wrap::All`) makes mbx defer the whole build. Forwarding each unselected, non-incremental compile from rust2-ts back to the session's `mbx-rustc` (with any `--sysroot` the job adds, which mbx keys literally for a Nix-store path) reaches mbx, but the deferred session records no predictions: two cold targets gave 0 lookups for 118 forwarded compiles, against 107 of 112 hits for the same `cargo check` without the wrapper.
   - mbx caches dependencies around a `RUSTC_WORKSPACE_WRAPPER` (`Wrap::Workspace`), but Cargo runs that wrapper only for workspace members (`ws.is_member`), and the browser root's path dependency on the package is not one, so the package compiles through mbx as a plain dependency and is never translated.
   - The deferred-session bypass is not new to 2.0: mbx has bypassed wrapper chaining since 1.31, per [jdx/mr-boxington#1078](https://github.com/jdx/mr-boxington/discussions/1078).
   - Uncached baseline: a cold moq-net translation on Windows took about 36 s of cargo time (`-Zbuild-std`, no sysroot).

Decided 2026-12-02 (maintainer, /quest-import):

- ✅ Agent files an upstream `jdx/mr-boxington` Discussion with measured repro, then waits for release (rejected: wait passively without filing a Discussion).

Decided 2026-12-09 (maintainer, [/quest-run](https://github.com/kixel-ai/rust2/pull/1298#issuecomment-7575908499)):

- ✅ Park this quest and stop searching for a route; keep the findings above and [the driver shim follow-up](/quest/m1/driver-mbx-shim.md) (rejected: an upstream mbx Discussion asking that a deferred wrapper's calls back into `mbx-rustc` look up, translating when rust2-ts runs as the compiler (`Wrap::Workspace` relying on mbx bypassing the incremental compile), and a members-only route that leaves moq-net uncached).

## Parked

- until [vango](/quest/m1/vango/README.md) changes how builds run - neither mbx route reaches the browser root's package; once vango drives rustc itself, revisit whether rust2-ts dependencies can share its cache instead, and pick the route and the empty-target verification (hits, byte-identical output and source maps, invalidation on a dependency body, flag value, or wasm sysroot change) from there.

## Closes

- [#1250](https://github.com/kixel-ai/rust2/issues/1250)
