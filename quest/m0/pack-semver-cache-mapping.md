# [S] Give rust2-pack semver builds stable isolated cache mappings

## Goal

Give `rust2-pack`'s `cargo-semver-checks` fixture and baseline builds stable, isolated cache mappings so identical multi-target rustdoc builds restore from the build cache across runs and worktrees with zero unmapped-path bypasses, while keeping edited fixtures isolated and retaining all multi-target and API-break coverage.

## Plan

During local macOS arm64 CI for [PR #1744](https://github.com/kixel-ai/rust2/pull/1744), the `package_semver` lane passed with 14 `mbx` bypasses and repeated "absolute path has no stable cache mapping" warnings for prediction restore and result storage under random temporary directories.

- Address both random `tempfile::tempdir()` allocations: the copied crate checkout in `copy()` of [semver.rs](/ffi/pack/tests/semver.rs) and `baseline_root` (`scratch`) in `freeze::api()` of [freeze.rs](/ffi/pack/src/freeze.rs), together with `cargo-semver-checks`'s nested `target/semver-checks/...` directories.
- Map nested Cargo source and output paths separately to verify which paths trigger bypasses, then adopt a clean workspace-relative/canonical path layout that caches cleanly under both `mbx` today and `vango-shim` after [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md):
  - Keep per-test edited fixtures and final outputs isolated without introducing directory-wide Cargo lock serialization across parallel target builds (per [PR #1485](https://github.com/kixel-ai/rust2/pull/1485)).
  - Handle macOS resolved vs symlinked path spellings (`/var` vs `/private/var`, `/tmp` vs `/private/tmp`) consistently (per [PR #1126](https://github.com/kixel-ai/rust2/pull/1126)).
- Verify across two separate worktrees on a pinned toolchain and `mbx` version that identical multi-target nested builds produce real cache restore hits with zero unmapped-path bypasses, and that editing a fixture still triggers the expected `Break::Features`, `Break::Lints`, and missing-target errors in [semver.rs](/ffi/pack/tests/semver.rs).

## Closes

- [#1846](https://github.com/kixel-ai/rust2/issues/1846)

## Related

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - path layout must cache cleanly under both mbx and vango-shim
