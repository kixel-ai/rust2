# [S] Reduce mixed release workflow fixture runtime on macOS

## Goal

Measure and reduce the macOS arm64 runtime of `run_opens_one_auto_merged_fix_pr_and_a_gated_pr_per_unit_then_publishes_each_merge` in [the release workflow tests](/release/tests/release.rs) below nextest's slow threshold while preserving both merge modes, real `cargo-semver-checks`/rustdoc API checks, tag-hook and publish assertions, and existing nextest thresholds.

## Plan

On `mini`, [the pure-crate PR](https://github.com/kixel-ai/rust2/pull/1744) reported `run_opens_one_auto_merged_fix_pr_and_a_gated_pr_per_unit_then_publishes_each_merge` as `SLOW` at 67.277 s after [PR #1777](https://github.com/kixel-ai/rust2/pull/1777).

- Profile on macOS arm64 (`mini`) from the post-[PR #1777](https://github.com/kixel-ai/rust2/pull/1777) baseline before cutting more Git calls; #1777 already trimmed fixture Git subprocesses on Windows with overlapping medians because publish and reconcile phases still dominated.
- Use tracing to split macOS wall time across fixture setup, real `cargo-semver-checks`/rustdoc API checks, Cargo packaging/publishing, Git subprocesses, and each publish/reconcile phase, then compare repeated alternating untraced A/B runs on the same arm64 host, toolchain, and cache state.
- Remove redundant subprocess work in the fixture or `rust2-release` without loosening assertions, stubbing API checks, or dropping either merge mode.
- Compare both the isolated fixture (`just release test run_opens_one_auto`) and the full release suite (`just release test`) separately so suite contention does not masquerade as a speedup.

## Hosts

- macos - reproduce and profile on Apple silicon

## Closes

- [#1844](https://github.com/kixel-ai/rust2/issues/1844)

## Related

- [Reduce macOS compiler fixture time](/quest/m0/macos-ffi-fixture-time.md) - separate macOS FFI and TypeScript fixture runtime work
- [Keep Windows release tests off synthetic rustup pins](/quest/m0/release-windows-fixture-toolchain.md) - separate Windows release fixture toolchain work
