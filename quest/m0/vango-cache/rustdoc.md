# [M] Cache rustdoc HTML runs in vango-shim

## Goal

HTML `cargo doc`, as moq-dev/moq's CI runs it for `-D warnings` doc lints, restores each crate's documentation from `vangod` across runs and worktrees instead of rerunning `rustdoc`, leaving `target/doc` byte-identical to an uncached stock `cargo doc`.

## Plan

[kixel-ai/rust2#1660](https://github.com/kixel-ai/rust2/pull/1660) put `vango-shim` in as Cargo's `RUSTDOC` and caches JSON runs. HTML runs pass through: rustdoc merges every crate into shared files (`search.index/` column files, `crates.js`, `src-files.js`, `trait.impl/`, `type.impl/`), so no one crate's run owns its output.

- Split each HTML run with rustdoc's nightly per-crate mode, setting `RUSTC_BOOTSTRAP=1` only in the rustdoc child's environment: `-Zunstable-options --merge=none --parts-out-dir=<dir>` writes the crate's own tree and a parts file without touching shared files. Cache that tree, the parts file, and the diagnostics (so `-D warnings` failures replay) as the action's outputs.
- After each hit or miss, rebuild the shared files with a no-input `--merge=finalize --include-parts-dir=<dir>...` over every parts dir in the target, listing the dirs and finalizing under one lock so parallel doc jobs cannot drop each other's crates. Finalize writes no `help.html` or `settings.html`, so the shim supplies them.
- The shim does the split rather than Cargo's nightly `-Zrustdoc-mergeable-info` because moq's doc gate runs stable Cargo (1.98.1). Bootstrap must not loosen stable checks: a crate enabling a nightly feature under `cfg(doc)` must still fail as stock does (for example, an empty `-Zallow-features=`).
- On a two-crate workspace this matched stock `cargo doc` byte for byte apart from those two pages.
- Verification: a differential test runs `cargo doc` through the shim across two worktrees and compares `target/doc` against an uncached stock `cargo doc` (paths aside), with a miss after a doc-comment edit and a `-D warnings` failure that replays from a hit.

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - reuses the rustdoc JSON caching [kixel-ai/rust2#1660](https://github.com/kixel-ai/rust2/pull/1660) shipped
