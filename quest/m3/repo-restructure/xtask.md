# [L] Finish the nightly FFI and release recipes in stable Rust

## Goal

Retire `ffi/justfile`, `ffi/msvc.ps1`, `sh/cut.py` and `sh/frozen.py`. Keep a thin root justfile for the Rust commands and standalone benchmarks. Preserve the workflow entry points, fixture behavior, and release checks.

## Plan

Decided 2026-12-11 and 2026-12-12 (maintainer, `/quest-plan` and [slice (a)](https://github.com/kixel-ai/rust2/pull/1674)): replace sub-justfiles in four independently gated PRs. Slice (a) landed the stable launcher, toolchain selection, and release, vango and driver recipes. [Slice (b)](https://github.com/kixel-ai/rust2/pull/1759) moves the TS recipes (including `flate` and the `bench.sh` launcher), the gate's FFI recipes and `standin-web-package`. Keep the root's dedicated `target/xtask` build, caller directory and Cargo environment isolation, and use `Repo::command` for children.

Decided 2026-12-13 (maintainer, `/quest-run`), amending the 2026-12-11 plan and the slice boundaries:

- Keep `sh/canary.sh` standalone because it changes the nightly pin before Nix evaluates. Keep `sh/promotion.py` and its test standalone because release merge groups pipe the verifier from `origin/main`. Fold frozen crate checks into `rust2-pack`. Only `cut` joins xtask in slice (d).
- Keep pin and stand-in code in xtask. One locked bare `.work/moq/repo.git` serves fixed `ffi` and `ts` worktrees alongside it. FFI and Swift revisions live in `moq.toml`, TS reads the model fixture's `moq-net` revision, and `bench/build/corpus.toml` stays independent. Keep the facades at `ffi/.work/moq-ffi{,-web}` for the bindings workflows and generation benchmark.
- Until (c), the root sends `ffi check|lint|test|fix|run|moq-c|moq-write|surface|standin|moq-pin` to xtask and forwards the rest to `ffi/justfile`. Its shims call the root for `standin`, `moq-write` and `moq-pin`, and its Swift build reads `moq.toml`. Keep `just ffi moq-c --check-surface` sharing one native export. The nightly projects all load xtask's stable workspace and lockfile.

### (c) Nightly FFI recipes

- Port `moq`, `moq-api`, `moq-node`, `moq-cpp`, `moq-cpp-run`, `moq-swift`, `moq-swift-run`, `census`, `protocol`, `shapes`, `corpus`, `corpus-update`, `browsers`, `sanitize`, `android`, `transcripts`, `macros`, and the `mbx-shim` and `mir-sysroot` guards. Check every caller in nightly, canary, bindings and valgrind workflows. Replace Just chains such as `moq-cpp '' moq-swift` with explicit commands sharing the export and static library.
- Move MSVC discovery and `swift-std` / `swift-collections` builds to `rust2-step` for xtask and `ffi/tests/fixtures.rs`. Replace the embedded PowerShell and direct Just calls there. Add `step/` to dispatch and selection tests for xtask, release, vango and driver when xtask links it.
- Move `self-profile`, `bench`, `bench-build`, `bench-rust`, `bench-android`, `bench-run`, `hooks`, `count`, `bench-program`, `caller-size` and their helpers into `bench/ffi/*.sh` behind the root shim. Keep `opt-level.sh`'s `just ffi moq-write` and update `simd128.sh`'s direct `count_langs=ts-node count` invocation to select the same program. Leave benchmark consolidation to [bench-consolidate](/quest/m3/bench-consolidate.md).
- Delete `ffi/justfile` and its forwarding branch and update dispatch tests. Record `workflow_dispatch` runs of nightly, canary and the bindings fixture workflow under PR validation.

### (d) Release checks

- Replace `sh/cut.py` and its tests with `xtask cut` and Rust tests, keeping the root `just cut` alias.
- Port `sh/frozen.py` and its tests into `ffi/pack`'s `rust2-pack-std crate`, reusing `git.rs` and `freeze.rs`. Update the dispatch map, `test_sh` and `test_package_std` without coupling package checks to xtask.
- Leave dispatch and coverage to [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md) and `sh/check-mise.py` to [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md).

Verify each slice with `just ci` on Linux, macOS and Windows, shellcheck and shfmt clean and xtask cached between invocations.

## Related

- [Cut rust2 workflows over to vangod and vango-shim](/quest/m0/vango-cache/rust2-cutover.md) - changes the shim env names xtask's toolchain builder and the remaining justfiles read; whichever lands second ports them
- [Port ffi/surface/surface.py to Rust](/quest/m3/repo-restructure/rust-surfaces.md) - replaces what slice (b)'s `surface` subcommand runs
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - narrows what an `xtask/` edit selects
- [Consolidate benchmark runners into Rust and swole](/quest/m3/bench-consolidate.md) - rewrites the bench scripts slice (c) moves under `bench/ffi/`
