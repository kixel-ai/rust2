# [S] Decouple Wrap::Workspace RUSTC from driver binary hash

## Goal

`rust2-ffi` (and every `Wrap::Workspace` driver in `rust2-driver`) compiles non-workspace dependency crates with stock nightly `rustc` (or an immutable thin shim fallback for standalone prebuilt binaries) instead of setting `RUSTC` to its own 48k-LOC executable, so rebuilding `rust2-ffi` no longer poisons `mbx` and triggers 302/302 cold `moq` dependency misses on every `ffi` PR.

Non-goals: switching `rust2-ts` off `Wrap::All` under `mbx` (already blocked on `mbx` MIR flags and owned by [vango-cache/rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), changing `rust2-ffi`'s `RUSTC_WORKSPACE_WRAPPER` facade extraction callback, or modifying `mbx` itself.

## Plan

Auditing merge-queue runs ([48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191), [48395292694](https://github.com/kixel-ai/rust2/actions/runs/48395292694)) showed `ffi_exports` logging `0 hits, 302 misses, 29 not looked up` (~51s wall / ~250+ CPU-s) whenever `rust2-ffi` relinks, because `driver/src/cargo.rs` sets `RUSTC` to `./rust2-ffi` under `Wrap::Workspace` and `mbx` hashes `$RUSTC`'s bytes into every crate's cache key.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Point `RUSTC` at stock `$NIGHTLY_SYSROOT/bin/rustc` when present, with a tiny immutable thin `rust2-rustc` shim fallback for standalone prebuilt binaries whose linked `librustc_driver` differs from host `rustc` (rejected: waiting for `vango-cache` to key on `rustc -vV`, which keeps paying 302 cold `moq` rebuilds on every `ffi` PR until cutover; always shipping a separate `rust2-rustc` binary in dev when stock `$NIGHTLY_SYSROOT/bin/rustc` is already on disk).

Implementation:
- In `driver/src/cargo.rs` (`Wrap::Workspace`) and `driver/src/rustc.rs`, resolve the matching nightly sysroot's `bin/rustc` (verified to match the driver's compiled `librustc_driver` version/commit via `-vV`, falling back to a minimal immutable shim or `exe` only when no matching `rustc` exists).
- Keep `RUSTC_WORKSPACE_WRAPPER` set to the driver executable so workspace/facade crates still run the extraction callback and `driver/src/metadata.rs` stale-source checks, while crates.io dependencies compile through stock `rustc` under `RUSTC_WRAPPER` (`mbx`).
- Verify in `ffi/extract/src/driver.rs` that `wrapped` detection still cleanly distinguishes workspace-wrapped invocations (where Cargo passes the resolved `RUSTC` as `args[1]`) from direct calls, and that `driver/src/rustc.rs` forwards non-facade workspace crates back to `RUSTC_WRAPPER` (`mbx`) using that same `RUSTC`.
- Measure before and after on `just ffi moq-c` after making a small edit to `ffi/src/kotlin.rs` (changing `rust2-ffi`'s binary hash): confirm `moq`'s third-party dependencies shift from `0 hits / 302 misses` to near-100% `mbx` hits and generated export output is byte-identical.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - eliminates rebuilding the monolithic binary for generator edits
- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - supersedes `mbx`'s binary-hash keying once cut over
