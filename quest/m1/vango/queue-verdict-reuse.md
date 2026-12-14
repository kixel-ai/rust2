# [M] Replay trusted merge-queue verdicts and pre-warm disjoint merge groups via vangod

## Goal

Eliminate redundant merge-queue test execution across disjoint or re-queued PRs by enabling strict trust-tier `vangod` verdict replay in `.github/workflows/queue-build.yml` (after `vangod` is live on the `public` runners) and exposing a trusted pre-warm entry point for speculative queue runs, so a merge group whose compiled artifacts and complete traced inputs match an earlier `trusted-ci` run replays its verdict in seconds while keeping local agent writes strictly unable to poison merge-queue or release artifacts.

Non-goals: allowing local agent or unreviewed runs to write compile action mappings or test verdicts that the `main`/`release` merge queue trusts, moving `quest land`'s speculative parallel queue runner orchestration out of `kixel-ai/quest` (tracked in [kixel-ai/quest#1742](https://github.com/kixel-ai/quest/issues/1742)), or weakening the rule that every landed merge-group tree has a verified trusted verdict for every affected target.

## Plan

Today every merge group re-runs every selected suite from scratch even when concurrent PRs touch disjoint modules (e.g. PR A touches `ts/` and PR B touches `ffi/`, or a PR is re-queued after an unrelated `main` merge, leaving `rust2-ffi`'s compiled artifacts and inputs byte-identical to a prior trusted run) or when a speculative queue run already built and tested the exact merge-group tree on an idle `public` runner.

Decided 2026-12-10 (maintainer `/quest-plan`, hardened in PR review for strict trust-tier provenance):
- ✅ Enable `trusted-ci` content-addressed verdict replay and speculative trusted pre-warming in `queue-build.yml`, gated on `rust2-cutover` deploying `vangod` to `public` runners, while preserving the strict one-way trust boundary from [the local cache](/vango/README.md), [the remote cache](/vango/README.md#remote-cache), and `queue-build.yml:37-41` (rejected: letting agent/dev sessions warm `trusted-ci` compile action mappings or verdicts, which would let a poisoned action mapping slip an untrusted binary into `main`/`release`; editing `queue-build.yml` before `vangod` reaches the `public` runners, which would wedge the merge queue).

Implementation:
- **Strict one-way trust provenance (zero untrusted inputs to `trusted-ci`):**
  - Merge-queue compile action lookups and test verdict lookups read **only** from the `trusted-ci` namespace written exclusively by authenticated `main`/`release` `merge_group` runs (or speculative pre-warm runs executing under the exact same allowlisted `main`-workflow OIDC trust boundary on reviewed, maintainer-picked merge-group trees).
  - Local developer and agent sessions may **read** from `trusted-ci` (warming local worktrees from the merge queue) and write only to their own agent/dev namespace; the merge queue never reads action->output mappings or verdicts from agent/dev namespaces (storage-level blob dedup may only share immutable content blocks once a trusted action independently produces the same digest, never via an untrusted action mapping).
- **Complete verdict action key (no filtered-pass leakage):**
  - Reuse [test-sandbox-and-preload](/quest/m1/vango/test-sandbox-and-preload.md)'s complete per-target verdict action key unchanged (including exact test selection/filter, batch test list, CLI args, host CPU capabilities, preload digest, the sandbox's stripped-ephemeral effective test-environment digest—with `queue-build.yml` keeping per-run `BASE` out of the test step's environment so per-run CI metadata never varies the key—per-target `.rcgu.o` + full transitive build/native/dylib + `CARGO_BIN_EXE_*` + baseline executable digests, applied patch digests, and traced runtime fixture inputs) and [foreign-actions](/quest/m1/vango/foreign-actions.md)'s complete foreign action key, so a filtered or partial test run can never satisfy a full merge-group target.
  - Never replay scheduled/flaky-sensitive steps when `RUST2_FRESH=1` is set (preserving nightly fresh scheduling runs).
- **Speculative trusted pre-warming integration:**
  - Expose a `vango warm <base> <head>` entry point usable by allowlisted `public`-runner speculative jobs ([kixel-ai/quest#1742](https://github.com/kixel-ai/quest/issues/1742)) so an idle `public` runner running under the same `trusted-ci` OIDC policy can pre-build and verify the next picked PR's merge-group tree while the preceding group finishes; any pre-warm run outside that trust boundary writes nothing to `trusted-ci`.
- **Verify:**
  - Confirm `trusted-ci` rejects action mappings and verdicts written by an agent/dev principal even when blob digests match.
  - Confirm a filtered test run (`-p` / test name filter) never satisfies a full merge-group lookup.
  - Measure end-to-end merge-queue wall time and CPU on back-to-back disjoint PRs and on a re-queued PR after an unrelated `main` merge (verifying that two merge groups with identical build outputs and test inputs but different `GITHUB_RUN_ID`/`GITHUB_SHA`/`GITHUB_REF`/`BASE` values hit the cached verdict, while any real input, binary, or effective test-env change misses).

## Required

- [Cut rust2 workflows over to vangod and vango-shim after fleet deployment](/quest/m0/vango-cache/rust2-cutover.md) - ensures `vangod` is deployed on the `public` runners before `queue-build.yml` depends on it
- [Linux Landlock sandbox, deterministic preload, per-target vangod verdict cache, and foreign runners in vango test](/quest/m1/vango/test-sandbox-and-preload.md) - provides the complete per-target verdict action key and traced runtime input sets

## Related

- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - extends trusted verdict replay to foreign-language FFI/TS test suites
- [Per-test affected selection in vango test](/quest/m3/vango-affected-tests.md) - opt-in inner-loop `sancov` filtering (never used in the merge queue)
