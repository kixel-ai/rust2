# [L] Finish the release recipes in stable Rust

## Goal

Retire `sh/cut.py` and `sh/frozen.py`. Keep a thin root justfile for the Rust commands and standalone benchmarks. Preserve the workflow entry points, fixture behavior, and release checks.

## Plan

Decided 2026-12-11 and 2026-12-12 (maintainer, `/quest-plan` and [slice (a)](https://github.com/kixel-ai/rust2/pull/1674)): replace sub-justfiles in four independently gated PRs. Slice (a) landed the stable launcher, toolchain selection, and release, vango and driver recipes. [Slice (b)](https://github.com/kixel-ai/rust2/pull/1759) moved the TS recipes (including `flate` and the `bench.sh` launcher), the gate's FFI recipes and `standin-web-package`. Keep the root's dedicated `target/xtask` build, caller directory and Cargo environment isolation, and use `Repo::command` for children.

Decided 2026-12-13 (maintainer, `/quest-run`), amending the 2026-12-11 plan and the slice boundaries:

- Keep `sh/canary.sh` standalone because it changes the nightly pin before Nix evaluates. Keep `sh/promotion.py` and its test standalone because release merge groups pipe the verifier from `origin/main`. Fold frozen crate checks into `rust2-pack`. Only `cut` joins xtask in slice (d).
- Keep pin and stand-in code in xtask. One locked bare `.work/moq/repo.git` serves fixed `ffi` and `ts` worktrees alongside it. FFI and Swift revisions live in `moq.toml`, TS reads the model fixture's `moq-net` revision, and `bench/build/corpus.toml` stays independent. Keep the facades at `ffi/.work/moq-ffi{,-web}` for the bindings workflows and generation benchmark.
- [Slice (c)](https://github.com/kixel-ai/rust2/pull/1808) moved the remaining FFI recipes into xtask, the shared MSVC and Swift builders into `rust2-step` and binding benchmarks into `bench/ffi/*.sh`. Keep `just ffi moq-c --check-surface` sharing one native export. All nightly recipes build xtask from its own manifest and lockfile.

### (d) Release checks

- Replace `sh/cut.py` and its tests with `xtask cut` and Rust tests, keeping the root `just cut` alias. Exercise LF and CRLF manifests. On Windows the current anchored `git grep` misses `rust2-std` in CRLF blobs, omitting its preview and accepting rollbacks.
- Port `sh/frozen.py` and its tests into `ffi/pack`'s `rust2-pack-std crate`, reusing `git.rs` and `freeze.rs`. Update the dispatch map, `test_sh` and `test_package_std` without coupling package checks to xtask. Reject version rollback across ABI lines before the ABI shortcut. Compare the files from `cargo package --list` and dereference the license symlinks.
- Leave dispatch and coverage to [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md) and `sh/check-mise.py` to [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md).

Verify slice (d) with `just ci` on Linux, macOS and Windows, shellcheck and shfmt clean and xtask cached between invocations.

## Related

- [Cut rust2 workflows over to vangod and vango-shim](/quest/m0/vango-cache/rust2-cutover.md) - changes the shim env names xtask's toolchain builder and benchmark scripts read; whichever lands second ports them
- [Port ffi/surface/surface.py to Rust](/quest/m3/repo-restructure/rust-surfaces.md) - replaces what slice (b)'s `surface` subcommand runs
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - narrows what an `xtask/` edit selects
- [Consolidate benchmark runners into Rust and swole](/quest/m3/bench-consolidate.md) - rewrites the bench scripts slice (c) moves under `bench/ffi/`
