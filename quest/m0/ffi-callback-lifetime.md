# [L] Keep the FFI exporter and extractor available through the last callback

## Goal

Each run retains its exact CLI, `rust2-extract` and runtime dependencies through the last fixture, surface export and callback, even when another build replaces the binaries or mbx collects a target between commands. Overlapping CI and benchmark exports have independent writable outputs. Unchanged runs still hit the step cache.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Keep one immutable executable pair per invocation through the last callback and separate writable recipe outputs. [Matching Cargo features](https://github.com/kixel-ai/rust2/pull/1958) reduces relinks but cannot guarantee path lifetime.

Decided 2026-12-17 (afk, /quest-afk): Cover replacement and eviction together. Stage the pair and its runtime files under the invocation's control, outside collectible targets. A lease on one mbx target cannot protect both workspaces or prevent replacement.

[The process split](https://github.com/kixel-ai/rust2/pull/1883) left two callers holding Cargo paths after the builds exit. Trace `Tests::ffi` in `step/src/lib.rs` through its cross-process `ffi-pair` handoff and `build_exporter` in `xtask/src/ffi.rs` through `Driver` in `xtask/src/driver.rs`. Secure each build's files while they are still protected, then launch the staged CLI with the matching `RUST2_EXTRACT`. Preserve the pinned toolchain, overrides, loader paths and diagnostics through nested exports. `ffi/cli/src/cli.rs` must capture the staged CLI path in `CallbackContext` so `nightly/extract/src/callback.rs` can still invoke it. Release the files only after all children and consumers finish, including on failure.

Use stable paths for identical builds. Step keys include program and extractor paths and digests, so a new random directory per run would defeat reuse. Verify a repeat hits and changing either binary misses. When runs share a staged pair, each releases only its own hold. Reclaim the files after the last hold ends. Test one run exiting while another still needs the same pair for a pending callback. Separate overlapping `ffi/target/export/moq` writers and update each reader.

For each caller, evict the original nightly target after building and before invocation in a disposable managed-target fixture. Leave fleet retention unchanged. Drive late fixtures such as `lacks_recursion` and `leaf_profile` and the MoQ web surface export through real extraction and callback. Include the wait for a compile permit from [the duplicate report](https://github.com/kixel-ai/rust2/issues/1979). Also block a real extraction immediately before callback, replace the original pair with distinguishable binaries, run another export, then release the first. Verify both versions, generated trees, baseline checks and cleanup independently, including a failing callback.

## Closes

- [#1902](https://github.com/kixel-ai/rust2/issues/1902)
- [#1975](https://github.com/kixel-ai/rust2/issues/1975)
