# [S] Track resolved real paths for external symlinks in Vango verdict cache

## Goal

A cached verdict is reused only if each file it read still resolves to the same real path, with no new sandbox access.

## Plan

Decided 2026-12-21 (maintainer, `/quest-import`): ✅ Record and verify resolved real paths for traced file reads so repointed symlinks invalidate cached verdicts without granting any new sandbox access (rejected: skipping verdict caching whenever a test reads an external symlink, which would disable caching for TLS tests on Fedora; closing as too contrived).

[PR #2061](https://github.com/kixel-ai/rust2/pull/2061) added the Fedora TLS bundle rules in `vango/crates/vango/src/harness/sandbox.rs:214` and deferred full sandbox-aware symlink replay to this issue. Currently `vango/crates/vango-cache/src/trace.rs:96` follows symlinks and records only the original path, `vango/crates/vango/src/harness/verdict.rs:215` turns those into `fixture:` inputs, and `Inputs::rehash` hashes only mode and content. Repointing a symlink from inside the workspace to an outside file with byte-identical contents (or the reverse) therefore returns a stale cached pass even though an uncached sandboxed run fails with `PermissionDenied`.

- **Track resolved target identity:** record and verify the canonical/resolved real path for traced file reads (normalizing in-workspace targets relative to the workspace so cross-worktree hits are preserved, while external targets carry their resolved path) in the verdict cache input observation and rehash path, failing the cache match whenever a symlink's resolved target changes.
- **Preserve sandbox boundaries:** never add resolved external symlink targets to the Landlock/sandbox allowlist in `vango/crates/vango/src/harness/sandbox.rs`; keep the existing TLS bundle exceptions unchanged so sandbox enforcement is unaffected.
- **Verify both directions and TLS caching:** add tests proving that:
  1. Repointing a workspace symlink to a byte-identical file outside the sandbox misses the cache and fails with `PermissionDenied` under sandbox enforcement (and the reverse direction also misses rather than replaying a stale verdict).
  2. A test reading a symlinked external file permitted by the sandbox (such as a TLS bundle) still gets a warm cache hit when its resolved target and contents are unchanged.

## Hosts

- linux - exercises Linux Landlock sandbox and seccomp/ptrace file tracing

## Related

- [Cache local vango verdicts by reached functions and fixtures](/quest/m1/vango/affected-default-and-verdict-cache.md) - builds on the same traced fixture input set

## Closes

- [#2083](https://github.com/kixel-ai/rust2/issues/2083)
