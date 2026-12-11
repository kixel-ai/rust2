# [M] Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch

## Goal

Use `vangod`'s per-action observed input sets (recorded by `vango-shim` and `vango test` read tracing) to drive `just ci` target selection directly from `git diff`, selecting exact test binaries and per-language FFI lanes instead of coarse hand-maintained regexes in `sh/dispatch.sh` and retiring the 90-minute cold `strace` coverage job (`sh/coverage.py`).

Non-goals: duplicating `quest`'s cross-repo polyglot blast-radius engine ([kixel-ai/quest#1784](https://github.com/kixel-ai/quest/issues/1784), [kixel-ai/quest#1787](https://github.com/kixel-ai/quest/issues/1787)), or allowing a silent false-negative skip when a file is new, deleted, or untraced.

## Plan

`sh/dispatch.sh` is 480 lines of static regexes audited nightly by a slow 90-minute cold `strace` job (`sh/coverage.py`). Coarse module regexes lack per-language FFI granularity (even after [ffi-split](/quest/m1/ffi-split/README.md)) and still risk over-triggering unrelated suites whenever shared files move. Meanwhile, `vango-cache`'s Linux tracer and linker depfiles already capture the exact transitive files every compile and test action reads.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Build traced dynamic CI dispatch over `vangod`'s observed input sets, replacing static `sh/dispatch.sh` regexes and retiring `sh/coverage.py` once verified (rejected: keeping hand-maintained regexes and the 90-minute cold `strace` job permanently).

Implementation:
- **Export observed input manifests from `vangod`:**
  - Record per-lane / per-test-target transitive workspace input sets (repo-relative paths opened, stat'd, or directory-listed during a full `main` run) into a compact manifest stored in `vangod`'s CAS keyed by `main` commit SHA.
  - Expose `vango affected --base <sha>` (and a JSON interface consumable by `quest test` / [kixel-ai/quest#1782](https://github.com/kixel-ai/quest/issues/1782) / [kixel-ai/quest#1774](https://github.com/kixel-ai/quest/issues/1774)) that intersects `git diff --name-status <base>` against the recorded input sets to return the exact affected Rust test targets and foreign language lanes.
- **Sound conservative fallback rules:**
  - Any added or deleted file whose parent directory was listed by a target selects that target.
  - Any untraced file, missing baseline manifest for `<base>`, or structural change (`flake.nix`, `flake.lock`, `rust-toolchain*.toml`, root `Cargo.toml`/`Cargo.lock`) falls back conservatively to the full affected set, never silently skipping a lane.
- **Cutover and verification:**
  - Run `vango affected` in shadow mode alongside `sh/dispatch.sh` + `sh/coverage.py` across a full week of `main` commits, asserting zero false negatives (every lane that failed or changed behavior was selected) and measuring CPU saved by per-language/per-target selection.
  - Once shadow verification passes, wire `just ci` to traced dispatch and retire `sh/coverage.py` and the `coverage` job from `.github/workflows/nightly.yml`.

## Required

- [Drop-in vango-shim with linker depfiles, Linux mount canonicalization, and input tracing](/quest/m0/vango-cache/shim-and-tracing.md) - supplies Linux read tracing and linker depfile input sets
- [Core vango test runner, launch-table dispatch, and per-target vangod cache](/quest/m1/vango/test-runner.md) - tracks per-target test runtime inputs in `vangod`

## Related

- [Eliminate workflow fan-out and split fixture workspaces out of root Cargo.toml](/quest/m0/dispatch-workflow-and-fixtures.md) - immediate regex and workspace cleanup ahead of traced dispatch
- [Split rust2-ffi into stable per-language crates over rust2-ir](/quest/m1/ffi-split/README.md) - unlocks per-language FFI lane granularity once backends are separate crates
- [Per-test affected selection in vango test](/quest/m2/vango-affected-tests.md) - adds intra-crate `sancov` per-test filtering inside a single compiled binary
