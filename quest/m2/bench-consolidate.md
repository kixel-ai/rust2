# [L] Consolidate benchmark runners into Rust and swole

## Goal

Consolidate the repository's four separate benchmark harnesses ([bench/build/run.sh](/bench/build/run.sh) and [bench/build/nix.sh](/bench/build/nix.sh) + `.jq` report scripts and `nix.nix`, [bench/ffi/report.py](/bench/ffi/report.py) + the FFI bench recipes (moved verbatim from `ffi/justfile` into `bench/ffi/*.sh` by [xtask](/quest/m1/repo-restructure/xtask.md)), [bench/generation/run.py](/bench/generation/run.py), and `nightly/ts/bench/main.ts` orchestration) into Rust under `bench/` / `xtask`, reusing `kixel-ai/swole` for measurement and report schemas where it fits and filing missing multi-language or build-timing runner features as issues on `kixel-ai/swole`. This removes ~1.6k LOC of duplicated Bash/jq/Python/TypeScript timing, load-averaging, and Markdown table glue across `kixel-ai/rust2` and `moq-dev/moq` performance workflows, drops `jq` from `devShells.build-bench`, and unifies all four suites on one schema.

Non-goals: merging `kixel-ai/swole` back into `rust2` or into `vango` core (keep `kixel-ai/swole` standalone through its `0.1.0` publish and revisit folding `swole`/`rust2-release` into `vango` later), or changing benchmark corpus definitions in a way that invalidates historical comparison tables without documenting the boundary.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Consolidate FFI, build, generation, and TS benchmark orchestration/reporting into Rust, reusing `kixel-ai/swole` where it fits and filing any missing runner features on `kixel-ai/swole` (rejected: moving only the FFI bench runner into `xtask`; leaving benchmark runners out of scope).
- ✅ Keep `kixel-ai/swole` standalone through `0.1.0` and keep `vango` focused on stock-`rustc` build/test/cache/affected/exec (rejected: merging `swole` into `vango` now).

Implementation:
- Audit overlap between `bench/build`, `bench/ffi`, `bench/generation`, `nightly/ts/bench`, and `kixel-ai/swole` (`swole sim`, `swole quick`, `swole bench`, and `--program` support); file concrete `kixel-ai/swole` issues for any reusable multi-language or external-command timing/reporting gaps rather than reimplementing swole's measurement primitives locally.
- Move the remaining harness orchestration and Markdown report generation (build-speed corpus runner including migrating `bench/build/corpus.toml`'s `moq` pin, FFI multi-language timing + `swole sim` dispatch, generation-time edits, and TS route orchestration) into a single Rust benchmark crate / `xtask bench` command sharing `moq.toml` and `xtask`'s toolchain setup.
- Retire `bench/build/*.sh`, `bench/build/*.jq`, `bench/ffi/{measure,report}.py`, and `bench/generation/run.py` (keeping `bench/*/README.md` historical measurement tables intact and removing `jq` from `devShells.build-bench` if unused).
- Verify each benchmark suite (`build`, `ffi`, `generation`, `ts`) runs a smoke pass cleanly and produces equivalent Markdown reports.

## Required

- [Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask](/quest/m1/repo-restructure/xtask.md) - provides shared `moq` checkout, toolchain setup, and `xtask` CLI structure
