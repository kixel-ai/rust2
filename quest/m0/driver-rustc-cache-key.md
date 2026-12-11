# [S] Decouple Wrap::Workspace RUSTC from driver binary hash

## Goal

`rust2-ffi` (and every `Wrap::Workspace` driver in `rust2-driver`) sets `RUSTC` to a tiny, immutable `rust2-rustc` shim binary instead of its own 48k-LOC executable, so rebuilding `rust2-ffi` no longer poisons `mbx` and triggers 302/302 cold `moq` dependency misses on every `ffi` PR, while still routing build-script compiler probes to the consumer's `RUST2_FFI_RUSTC` and preserving `driver/src/metadata.rs` stale-source checks for incremental local dependencies.

Non-goals: switching `rust2-ts` off `Wrap::All` under `mbx` (blocked on `mbx` MIR flags and owned by [vango-cache/rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md)), changing `rust2-ffi`'s `RUSTC_WORKSPACE_WRAPPER` facade extraction callback, or modifying `mbx` itself.

## Plan

Auditing merge-queue runs ([48648762191](https://github.com/kixel-ai/rust2/actions/runs/48648762191), [48395292694](https://github.com/kixel-ai/rust2/actions/runs/48395292694)) showed `ffi_exports` logging `0 hits, 302 misses, 29 not looked up` (~51s wall / ~250+ CPU-s) whenever `rust2-ffi` relinks, because `driver/src/cargo.rs` sets `RUSTC` to `./rust2-ffi` under `Wrap::Workspace` and `mbx` hashes `$RUSTC`'s bytes into every crate's cache key.

Decided 2026-12-10 (maintainer `/quest-plan`, refined in PR review after catching build-script probe and stale-metadata invariants):
- ✅ Always use a minimal, immutable `rust2-rustc` shim binary as `Wrap::Workspace` `RUSTC` (whose binary hash changes only on 6-week nightly toolchain bumps or rare `driver/src/metadata.rs` edits, never on `ffi/src/` or `ffi/extract/` edits) (rejected: pointing `RUSTC` directly at raw stock nightly `rustc`, which breaks `ffi/extract/src/driver.rs:59-66` build-script probe routing to `RUST2_FFI_RUSTC` tested by `channel` at `ffi/tests/fixtures.rs:8388-8433`, and skips `driver/src/metadata.rs` `Fresh` stale-source checks on incremental path dependencies; waiting for `vango-cache`, which keeps paying 302 cold `moq` rebuilds on every `ffi` PR until cutover).

Implementation:
- Add a tiny `rust2-rustc` binary in `driver/` (built beside `rust2-ffi` and linked only to `rust2-driver` / `librustc_driver`, with zero generator or extractor code so its bytes stay identical across `ffi/` edits).
- Behavior of `rust2-rustc`:
  - **Build-script probes (`CARGO_CFG_TARGET_ARCH` set):** when the invoking driver sets a consumer probe compiler (e.g., via a driver-generic probe env var that `rust2-ffi` populates with `RUST2_FFI_RUSTC` and `RUST2_FFI_ADDED`), strip the added flags and exec that consumer compiler (preserving `ffi/extract/src/driver.rs:59-66` so `rustversion`/`autocfg` probes never see nightly when stable will compile the glue, keeping `channel` green). When no consumer probe compiler is set (as with `rust2-lean`, which also uses `Wrap::Workspace` at `driver/lean/src/cli.rs:141` without `RUST2_FFI_*`), answer the probe directly with `rust2-rustc`'s linked nightly just as `Invocation::Direct` does today.
  - **Ordinary compilation (`Direct` calls from Cargo / `mbx`):** compile through `driver/src/rustc.rs`'s `Fresh` callback (`metadata::stale(tcx)` check), preserving stale-byte-offset detection for incremental local/path dependencies (such as `moq-net` under a re-exported facade) even when no extraction job ran.
- In `driver/src/cargo.rs` (`Wrap::Workspace`), set `RUSTC` to `rust2-rustc` (located beside `current_exe()`, falling back to `current_exe()` only if absent) and keep `RUSTC_WORKSPACE_WRAPPER` set to the driver executable (`rust2-ffi`, `rust2-lean`), updating `ffi/extract/src/driver.rs` and `driver/src/rustc.rs` `wrapped` detection to match `RUSTC` cleanly and forward non-facade workspace crates back to `RUSTC_WRAPPER` (`mbx`) with `rust2-rustc`.
- Ensure `ffi/justfile`, `driver/justfile`, and `ffi/tests/fixtures.rs` build `rust2-rustc` alongside `rust2-ffi` and `rust2-lean` (or build it via Cargo artifact/bin dependency) so both CLI runs and tests find it beside the driver.
- Verify:
  1. Run `just ffi test channel` (verifying stable build-script probes never leak `channel_nightly`), `rust2-pub::metadata` (`warm_metadata_names_current_sources`, verifying `Fresh` stale-source detection), and `rust2-lean` on a crate with a build-script `$RUSTC` probe (e.g. `just driver test` + `rust2-lean` fixture / `just driver lean-fixture` in the Lean shell, since `driver/` diffs do not auto-select `lean` in `sh/dispatch.sh`).
  2. Measure `just ffi moq-c` before and after a small edit to `ffi/src/kotlin.rs`: confirm `rust2-rustc`'s bytes stay unchanged, `moq`'s third-party dependencies shift from `0 hits / 302 misses` to near-100% `mbx` hits, and generated export output is byte-identical.

## Related

- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - eliminates rebuilding the monolithic binary for generator edits
- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - supersedes `mbx`'s binary-hash keying once cut over
