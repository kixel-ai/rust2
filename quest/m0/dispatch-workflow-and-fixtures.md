# [M] Eliminate workflow fan-out and split fixture workspaces out of root Cargo.toml

## Goal

Stop unmapped `.github/workflows/*.yml` edits from triggering all 7 modules in `sh/dispatch.sh` (23 of the last 100 commits on `main`), and move the 96 fixture crates out of root `Cargo.toml` into dedicated `ffi/fixtures/Cargo.toml` and `ts/fixtures/Cargo.toml` workspaces so root `Cargo.toml` holds only the 7 real nightly crates, manifest edits in `ffi/` no longer trigger `test ts`, and `cargo metadata`/`cargo shear`/IDE overhead drops across every command.

Non-goals: consolidating `ts/fixtures/lang/*` crates into fewer crates (owned by [ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md)), replacing `sh/dispatch.sh` with traced dynamic dispatch (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), or changing which checks run when a workflow file actually affects a module.

## Plan

Auditing the last 100 commits on `main` showed 28/100 triggered full-repo runs ("running everything but lean", 6-12 min queue wall), with `.github/workflows/*.yml` responsible for 23 of those triggers even though only `.github/workflows/std.yml` is read by a test (`ffi/release/test_package.py:1682`) and `actionlint` validates every workflow in `check_lint` in <0.5s. Root `Cargo.toml` also lists 103 workspace members (96 fixtures, 74 under `ts/fixtures/lang/`, only 7 real crates), forcing `sh/dispatch.sh` to fan out `ffi/Cargo.toml` edits to `driver` + `ffi` + `ts` because Cargo loads every member manifest on any build.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Split `ts/fixtures/` and `ffi/fixtures/` into their own workspaces with their own `Cargo.lock` files (rejected: keeping one root `Cargo.toml` and only consolidating `ts/fixtures/lang/*` in place, which leaves `ffi/Cargo.toml` edits triggering `test ts` and keeps fixture crates inside every root `cargo metadata` / `cargo shear` / `rust-analyzer` invocation).

Implementation:
- **Workflow scoping in `sh/dispatch.sh`:**
  - Map `.github/workflows/std.yml` under `scope[package]` (read by `ffi/release/test_package.py`).
  - Add the remaining `.github/workflows/*.yml` files (and `.github/actionlint.yaml`) to `lints` so `check_lint`'s `actionlint` checks them without fanning out to Rust/TS/FFI test suites, keeping `queue-build.yml` and `queue.yml` mapped cleanly (verify with `sh/coverage.py` that no module reads them).
- **Split fixture workspaces:**
  - Create `ffi/fixtures/Cargo.toml` (holding `ffi/fixtures/*` and its own `Cargo.lock`) and `ts/fixtures/Cargo.toml` (holding `ts/fixtures/*` and `ts/fixtures/lang/*` and its own `Cargo.lock`, preserving existing standalone workspaces like `model`, `bindgen`, `encoder`).
  - Shrink root `Cargo.toml` `members` to the 7 real nightly crates (`driver`, `driver/lean`, `driver/pub`, `ffi`, `ffi/extract`, `ffi/ir`, `ts`), keeping shared workspace metadata/lints/profiles consistent across the fixture workspaces.
  - Update `ffi/tests/fixtures.rs`, `ts/tests/fixtures.rs`, `justfile` (`fix`), `ffi/justfile`, `ts/justfile`, and `sh/dispatch.sh` (`standalone` / `members` detection and `cargo shear`/`cargo sort` checks) so each fixture workspace is linted, formatted, sorted, and selected only for its owning module.
  - Keep `sh/dispatch.test.py` and `sh/coverage.py` green, verifying that editing `ffi/Cargo.toml` selects only `ffi` (not `ts`/`driver`), editing `.github/workflows/nightly.yml` selects only `lint`/`quest`, and `just gate` passes cleanly.

## Related

- [Consolidate ts/fixtures/lang/* without regressing #474 isolation](/quest/m0/ts-consolidate-lang-fixtures.md) - further shrinks `ts/fixtures/lang/*` inside `ts/fixtures/`
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - supersedes hand-maintained `sh/dispatch.sh` regexes once `vangod` tracing lands
