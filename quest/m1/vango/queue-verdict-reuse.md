# [M] Share vangod CAS and replay verified test verdicts across local dev and merge queue

## Goal

Eliminate duplicate compilation and test execution between local agent `just ci` runs and the self-hosted `public` merge queue by wiring trust-tiered `vangod` CAS sharing and content-addressed test verdict replay into `.github/workflows/queue-build.yml`, so a merge group whose compiled binaries and traced inputs match a trusted run replays its verdict in seconds instead of re-running 6-12 minutes of tests.

Non-goals: trusting unreviewed/untrusted contributor runs in the merge queue's verdict tier, moving `quest land`'s speculative parallel queue runner orchestration out of `kixel-ai/quest` (tracked in [kixel-ai/quest#1742](https://github.com/kixel-ai/quest/issues/1742)), or weakening the rule that every landed merge-group tree has a verified result for every affected input digest.

## Plan

Today an agent runs `just ci` locally (burning ~1,000-3,400 CPU-s), pushes, and the merge queue re-runs the exact same tests from scratch on the same host/tailnet even when concurrent PRs touch disjoint modules (e.g. PR A touches `ts/` and PR B touches `ffi/`, leaving `rust2-ffi`'s binary and inputs byte-identical in the combined merge group).

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Wire trust-tiered `vangod` CAS sharing and content-addressed verdict replay across local dev and the `public` merge queue, coordinating speculative merge-group pre-warming with [kixel-ai/quest#1742](https://github.com/kixel-ai/quest/issues/1742) (rejected: keeping local dev and merge-queue caches/verdicts strictly isolated so every merge group re-executes unchanged suites from scratch).

Implementation:
- **Trust-tier policy between local dev and merge queue:**
  - Keep strict `SO_PEERCRED` / OIDC namespace separation from [daemon-cas](/quest/m0/vango-cache/daemon-cas.md) and [remote-hub-and-s3](/quest/m0/vango-cache/remote-hub-and-s3.md):
    - **Compile artifacts** (`.rlib`, `.rmeta`, foreign build outputs) from maintainer/agent local runs warm the shared `vangod` hub under a read-verified tier or verified rebuild policy so the queue starts warm; only `main`/`release` merge-queue runs write to the `trusted-ci` verdict tier (or signed maintainer-host verdicts if explicitly enabled by host policy).
    - **Test verdicts**: in `queue-build.yml`, look up per-target and foreign-action test verdicts in the `trusted-ci` tier keyed strictly by compiled artifact digests + traced runtime input digests + toolchain/env digest. When PR B's merge group produces byte-identical `ffi` artifacts and traced inputs to a prior `trusted-ci` run (or a pre-warmed speculative run of the same merge tree), replay the passing verdict immediately.
  - Never replay scheduled/flaky-sensitive tests when `RUST2_FRESH=1` is set (preserving nightly fresh scheduling runs).
- **Speculative pre-warming integration:**
  - Expose a clean `vango warm <base> <head>` / merge-tree pre-warm entry point that `quest land` ([kixel-ai/quest#1742](https://github.com/kixel-ai/quest/issues/1742)) can invoke on idle `public` runners while the active merge group finishes, populating `vangod` before GitHub's `merge_group` job starts.
- **Verify:** measure end-to-end merge-queue wall time and CPU on back-to-back disjoint PRs (e.g. a `ts` PR followed by an `ffi` PR) and on a re-queued PR after an unrelated `main` merge, confirming zero stale replays when any input or binary digest changes.

## Required

- [HTTP/2 tailnet hub in vangod and immutable S3/R2/B2 CI backend](/quest/m0/vango-cache/remote-hub-and-s3.md) - provides OIDC/bearer trust-tiered remote CAS and hub serving
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - provides per-target splice-safe verdict keys and traced runtime input sets

## Related

- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - extends cross-run verdict replay to foreign-language FFI/TS test suites
- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - switches `queue-build.yml` from `mbx` to `vangod`
