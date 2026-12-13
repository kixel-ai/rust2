# [M] Give xtask its own workspace and lockfile

## Goal

A root `Cargo.lock` bump, or a manifest or target change to a stable workspace member the nightly workspace doesn't load by path, no longer selects the driver, `ffi`, `interop` and `ts` lanes in `sh/dispatch.sh`. Those lanes still select on every `xtask/` edit, and the root recipes, the generation benchmark and the `xtask` lanes keep working on Linux, macOS and Windows.

## Plan

Decided 2026-12-13 (maintainer, [PR #1759](https://github.com/kixel-ai/rust2/pull/1759#issuecomment-7679511082)), reversing slice (a)'s placement of xtask in the root workspace: every nightly lane builds xtask with `cargo build -p xtask` before it runs, which reads the root workspace's members and lockfile, so [slice (b)](https://github.com/kixel-ai/rust2/pull/1759) had to add `Cargo.lock` and the stable loads to those lanes' scopes.

- Make `xtask/` a workspace of its own, with an `xtask/Cargo.lock` and its lints inline, and add it to the root `exclude`. Keep its `target/xtask` target directory and its environment isolation.
- Build it with `--manifest-path xtask/Cargo.toml` in the root `justfile`, `bench/generation/run.py`, `test_xtask` and `check_xtask`, and update the launcher assertions in `sh/dispatch.test.py`.
- In `sh/dispatch.sh`, drop `Cargo\.lock$` from the driver, `ffi`, `interop` and `ts` scopes and drop those modules from `stable_modules`. Keep `xtask/` in each scope that launches through xtask. A path dependency xtask later takes on `step/` (slice (c) of [xtask](/quest/m3/repo-restructure/xtask.md)) adds `step/` to the same scopes. Update `sh/dispatch.test.py`'s `STABLE_LOAD` and lockfile cases, and check the new patterns with `sh/coverage.py`.
- Update the xtask quest's "nightly projects all load xtask's stable workspace and lockfile" line.

## Related

- [Finish the nightly FFI and release recipes in stable Rust](/quest/m3/repo-restructure/xtask.md) - owns the xtask launcher this changes
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - would make the extra selection disappear on its own, later
