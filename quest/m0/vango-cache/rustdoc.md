# [S] Cache rustdoc runs in vango-shim

## Goal

`cargo doc`, including `--output-format=json` as `rust2-release` runs it, restores each crate's documentation from `vangod` across runs and worktrees instead of rerunning `rustdoc`.

## Plan

Cut from [shim-and-tracing](/quest/m0/vango-cache/shim-and-tracing.md) by the maintainer on 2026-12-11. Its Goal named rustdoc, but its plan and verification never did. `vango-shim` passes rustdoc through today, since Cargo does not run `RUSTC_WRAPPER` for it.
- Cargo runs `rustdoc` through `RUSTDOC`, not a wrapper, so the `cargo` shim sets `RUSTDOC` to the shim in `rustdoc` mode and keeps any value already set.
- Key as for rustc (arguments, path tokens, dep-info inputs, `--extern` crates). Capture the crate's own files in the shared `target/doc` tree, which is its `<crate>/` directory, its search-index entries, and its JSON file. Never restore another crate's shared files (`search-index.js`, `crates.js`, `static.files/`): rustdoc merges those, so leave them to it, or cache the merge as its own action.
- Verification: `cargo doc` and `rust2-release`'s JSON runs across two worktrees, with byte-identical JSON and a miss after a doc-comment edit.

## Related

- [Embed cargo-semver-checks in-process in rust2-release](/quest/m2/release-api-diff.md) - reuses cached rustdoc JSON
