# [S] Stop vango-shim's detached uploads failing when an output's mtime changes after the shim returns

## Goal

`vango-shim`'s detached upload ([kixel-ai/rust2#1650](https://github.com/kixel-ai/rust2/pull/1650)) stores every successful compile. Today, about 1 in 5 runs of the shim's integration tests on a loaded host fails `rustdoc_json_restores_in_another_worktree` ([kixel-ai/rust2#1660](https://github.com/kixel-ai/rust2/pull/1660)): during `cargo doc`, the upload of `util`'s check compile ends with `Invalid("output changed during upload")` (`vango-cache/src/client.rs`, `upload`), so that result is lost without a warning on the build's stderr, and the next phase's hit count comes up short. Found while reviewing [kixel-ai/rust2#1669](https://github.com/kixel-ai/rust2/pull/1669); it reproduces on `main` without that PR.

## Plan

- Make the error name the output, which it does not today, and reproduce the failure with `just vango test -E 'binary(shim)'` until it fails. Find what touches that output's inode after the shim returns. Cargo touches or uplifts outputs once rustc exits, and a later unit's rustdoc or rustc can also open them.
- Fix the cause, not the test. If Cargo's own post-compile touch changes only the mtime, compare the content's identity (length plus a digest of what was streamed), not the mtime. If something really rewrites the output, take the result before returning, as the shim does on Windows.
- Verification: the test passes 20 runs in a row alongside the other shim tests, and a broken variant (a deliberate in-place rewrite during the upload) still commits nothing.

## Related

- [Cache rustdoc HTML runs in vango-shim](/quest/m0/vango-cache/rustdoc.md) - extends the same rustdoc test surface
