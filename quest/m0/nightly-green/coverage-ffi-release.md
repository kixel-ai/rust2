# [S] Keep ffi's cold build inside its dispatch scope

## Goal

Nightly's "Dispatch coverage (ffi)" passes its check: every path of the checkout a cold
`sh/dispatch.sh ci --only=ffi` reads is one whose diff selects ffi.

## Plan

The job runs ffi's suite to the end again since its loom models were optimized
([#1161](https://github.com/kixel-ai/rust2/pull/1161)). On that PR's dispatched Nightly it
then failed the check
([job 143034113427](https://github.com/kixel-ai/rust2/actions/runs/46756698899/job/143034113427)):

```
ffi: reads 1181 paths of the checkout, 10 of whose diffs skip it
  ffi/FACADE.md
  ffi/release (a diff adding ffi/release/coverage-probe)
  ffi/release/README.md
  ffi/release/backend.py
  ...
```

[#1142](https://github.com/kixel-ai/rust2/pull/1142) gave rust2-ffi a build script
(`build = "../driver/rpath.rs"`). Until a build script has run once, cargo fingerprints it by
its package's files: on a cold build it lists the package through git, stats every file
under `ffi/`, and opens each directory, `ffi/release` included, to look for nested packages.
`sh/dispatch.sh` keeps `ffi/release/` (the package module's) and `ffi/FACADE.md` (prose,
under `lints`) out of ffi's scope. Reproduced locally by deleting
`target/debug/build/rust2-ffi` and `target/debug/.fingerprint/rust2-ffi-*` and tracing
`just ffi test --no-run`: exactly these 10 paths. A package `exclude` drops the file stats
but not the directory open, and an `include` allowlist still opens `ffi/release` and stats
`ffi/release/Cargo.toml`, so no manifest setting avoids the read.

Decided 2026-12-01 (maintainer, /quest-run): ✅ widen ffi's dispatch scope in
`sh/dispatch.sh` to cover `ffi/release/` and `ffi/FACADE.md`: drop `except[ffi]`, and drop
both `ffi/FACADE.md` and `ffi/release/README.md` from `lints` (dispatch filters `lints` paths
before matching any project), updating the dispatch tests to match. A release-script or
facade-doc diff then also runs ffi, cheap under mbx and the replayed exports, runs, and loom
verdicts, and coverage keeps its rule that a read is a read. (rejected: drop rust2-ffi's build
script, which undoes part of #1142's design; special-case cargo's file listing in
`sh/coverage.py`, which could hide a real read cargo makes)
