# [S] Cache rustdoc HTML runs in vango-shim

## Goal

HTML `cargo doc`, as moq-dev/moq's `-D warnings` doc lints run it, restores each crate's documentation from `vangod` across runs and worktrees instead of rerunning `rustdoc`, leaving `target/doc` byte-identical to an uncached run.

## Plan

[kixel-ai/rust2#1660](https://github.com/kixel-ai/rust2/pull/1660) put `vango-shim` in as Cargo's `RUSTDOC` and caches JSON runs. HTML runs pass through: rustdoc merges every crate into shared files (`search.index/` column files, `crates.js`, `src-files.js`, `trait.impl/`, `type.impl/`), so no one crate's run owns its output.
- Rustdoc 1.98's only per-crate split is nightly-only: `-Zunstable-options --merge=none --parts-out-dir=<dir>` writes the crate's own tree and a parts file without touching shared files, and `--merge=finalize --include-parts-dir=<dir>...` with no input crate rebuilds the shared files from parts. On a two-crate workspace that matched stock `cargo doc` byte for byte except that finalize writes no `help.html` or `settings.html`.
- Verification: `cargo doc` across two worktrees leaves `target/doc` byte-identical to an uncached run (paths aside), with a miss after a doc-comment edit.

## Waiting

- Maintainer: How should vango-shim cache HTML rustdoc runs, whose shared files merge every crate?
  - Nightly merge parts (Recommended) - run each crate with `--merge=none --parts-out-dir` under `RUSTC_BOOTSTRAP=1` scoped to the rustdoc child, cache its own tree and parts, and run `--merge=finalize` over the target's parts after each hit or miss; the shim writes `help.html` and `settings.html` itself or keeps them from a stock run, proven by a differential test against stock `cargo doc`
  - Cache lint results only - for `-D warnings` runs, cache only rustdoc's exit status and diagnostics and leave `target/doc` stale; the cheapest, but the tree no longer matches what rustdoc would write
  - Drop HTML caching - keep HTML runs uncached and delete this quest

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - reuses cached rustdoc JSON
