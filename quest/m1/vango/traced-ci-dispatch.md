# [M] Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch

## Goal

Use `vangod`'s per-action observed input sets (recorded by `vango-shim` and `vango test` read tracing) to drive `just ci` target selection directly from the existing changed-path collector (including untracked files and both sides of renames), selecting exact test binaries and per-language FFI lanes instead of coarse hand-maintained regexes in `sh/dispatch.sh` while replacing the 90-minute cold `strace` coverage job with an untraced full nightly `RUST2_FRESH=1` gate that refreshes the baseline manifest.

Non-goals: duplicating `quest`'s cross-repo polyglot blast-radius engine ([kixel-ai/quest#1784](https://github.com/kixel-ai/quest/issues/1784), [kixel-ai/quest#1787](https://github.com/kixel-ai/quest/issues/1787)), dropping the nightly full `RUST2_FRESH=1` gate runs, applying intra-crate `sancov` function-entry filtering (local `vango test`) to the merge queue, or allowing a silent false-negative skip when a file is new, deleted, or untraced.

## Plan

`sh/dispatch.sh` is 480 lines of static regexes audited nightly by a slow 90-minute cold `strace` job (`sh/coverage.py`). Coarse module regexes lack per-language FFI granularity (even after ffi-split) and over-trigger unrelated suites whenever shared files move. Meanwhile, `vango-cache`'s Linux tracer and linker depfiles already capture the exact transitive files every compile and test action reads.

Decided 2026-12-10 (maintainer `/quest-plan`, tightened in PR review):
- ✅ Build traced dynamic CI dispatch over `vangod`'s observed input sets, replacing static `sh/dispatch.sh` path-to-lane regexes while keeping full untracked/rename change collection, ancestor/rolling baseline manifests for merge-group bases, and an untraced full nightly `RUST2_FRESH=1` gate replacing `sh/coverage.py` (rejected: keeping hand-maintained regexes and the 90-minute cold `strace` job permanently; requiring an exact-SHA full manifest on every merge-group base, which would fall back to running everything on almost every queue run; deleting the full nightly gate runs).

Implementation:
- **Export and maintain rolling observed input manifests in `vangod`:**
  - Record per-lane / per-test-target transitive workspace input sets (repo-relative paths opened, stat'd, or directory-listed) into a compact manifest stored in `vangod`'s trusted CAS.
  - **Baseline manifest resolution for merge-group bases:** because `queue-build.yml` runs only diff-selected lanes and pushes to `main` rerun nothing, never require an exact-SHA full manifest on `<base>`. Instead:
    1. Seed the complete manifest from the full nightly `RUST2_FRESH=1` gate run on `main`, and carry per-target input sets forward incrementally after each passing merge-group run (updating only the targets that ran and keeping untouched targets' sets from the prior manifest).
    2. When resolving `<base>`, look up the manifest at `<base>` or walk back to the nearest `main` ancestor `A` with a manifest and intersect `A`'s manifest against all changed paths in `A..HEAD` (plus local untracked files).
- **Preserve full changed-path collection:**
  - Keep `sh/dispatch.sh`'s exact changed-path collector (`git diff --name-status --no-renames <ancestor>`, `git ls-files --others --exclude-standard` for untracked files, and both sides of renames), replacing only the path-to-lane matcher with `vango affected` (with a JSON interface consumable by `quest test` / [kixel-ai/quest#1782](https://github.com/kixel-ai/quest/issues/1782) / [kixel-ai/quest#1774](https://github.com/kixel-ai/quest/issues/1774)).
- **Sound conservative fallback rules:**
  - Any added or deleted file whose parent directory was listed by a target selects that target.
  - Any untraced file, missing ancestor manifest within bounded history, or structural change (`flake.nix`, `flake.lock`, `rust-toolchain*.toml`, root `Cargo.toml`/`Cargo.lock`) falls back conservatively to the full affected set, never silently skipping a lane.
- **Cutover and nightly gate preservation:**
  - Run `vango affected` in shadow mode alongside `sh/dispatch.sh` + `sh/coverage.py` across a full week of `main` commits, asserting zero false negatives and measuring CPU saved by per-language/per-target selection.
  - Once shadow verification passes, wire `just ci` to traced dispatch, retire `sh/coverage.py` (`strace`), and replace the `coverage` job in `.github/workflows/nightly.yml` with an untraced full gate under `RUST2_FRESH=1` (preserving fresh nightly scheduling samples like Kotlin's `owned` thread case and refreshing the baseline manifest daily; restrict nightly's OIDC write grant strictly to `nightly.yml` runs on `refs/heads/main` — scheduled or dispatched on `main` — and only into a manifest namespace, never admitting arbitrary-branch `workflow_dispatch` writes).

Decided 2026-12-15 (maintainer, `/quest-back` + pre-start `quest advise`): ✅ stage this quest behind [rust2-cutover](/quest/m0/vango-cache/rust2-cutover.md) and [the switch from nextest](/quest/m1/vango/strict-tests/switch.md) and address the nightly OIDC trust gap before rollout (rejected: starting ahead of fleet cutover and test parity).

## Required

- [Fleet cutover](/quest/m0/vango-cache/rust2-cutover.md) - establishes live `vangod` fleet/queue cache sharing before traced CI dispatch
- [Switch the test recipes from nextest to Vango](/quest/m1/vango/strict-tests/switch.md) - ensures `vango test` parity before relying on its observed input manifests for CI dispatch

## Related

- [Per-test affected selection in vango test](/bench/build/README.md#affected-tests) - local default `sancov` function-entry filtering (never used in the merge queue)
