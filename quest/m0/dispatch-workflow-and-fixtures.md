# [M] Eliminate workflow fan-out and split fixture workspaces out of root Cargo.toml

## Goal

Stop non-package `.github/` edits from triggering all 7 modules in `sh/dispatch.sh` (23 of the last 100 commits on `main`), and move the 96 fixture crates out of root `Cargo.toml` into dedicated `ffi/fixtures/Cargo.toml` and `ts/fixtures/Cargo.toml` workspaces so root `Cargo.toml` holds only the 7 real nightly crates, fixture manifest edits stay scoped to their owning module, and `cargo metadata`/`cargo shear`/IDE overhead drops across every command.

Non-goals: consolidating `ts/fixtures/lang/*` crates into fewer crates (owned by [ts-consolidate-lang-fixtures](/quest/m0/ts-consolidate-lang-fixtures.md)), replacing `sh/dispatch.sh` with traced dynamic dispatch (owned by [traced-ci-dispatch](/quest/m1/vango/traced-ci-dispatch.md)), or suppressing root member-manifest fan-out for the 7 real crates that remain in root `Cargo.toml`.

## Plan

Auditing the last 100 commits on `main` showed 28/100 triggered full-repo runs ("running everything but lean", 6-12 min queue wall), with `.github/workflows/*.yml` responsible for 23 of those triggers even though only `.github/workflows/std.yml` and `.github/workflows/bindings.yml` are validated by `ffi/release/test_package.py` (which checks `std.yml` and `bindings.yml`'s `SDIST_TARGETS` matrix) and `actionlint` validates every workflow in `check_lint` in <0.5s. Root `Cargo.toml` also lists 103 workspace members (96 fixtures, 74 under `ts/fixtures/lang/`, only 7 real crates), slowing every root `cargo metadata`/`cargo shear`/`rust-analyzer` call and fanning out fixture manifest edits across `driver`, `ffi`, and `ts`.

Decided 2026-12-10 (maintainer, `/quest-plan`):
- ✅ Split `ts/fixtures/` and `ffi/fixtures/` into their own workspaces with their own `Cargo.lock` files (rejected: keeping one root `Cargo.toml` and only consolidating `ts/fixtures/lang/*` in place, which leaves fixture manifest edits triggering `driver`/`ffi`/`ts` and keeps fixture crates inside every root `cargo metadata` / `cargo shear` / `rust-analyzer` invocation).

Implementation:
- **`.github/` scoping in `sh/dispatch.sh`:**
  - Map both `.github/workflows/std.yml` and `.github/workflows/bindings.yml` under `scope[package]` (both are checked by `ffi/release/test_package.py`).
  - Map the rest of `.github/` (all other `.github/workflows/*.yml`, `.github/actions/`, `.github/dependabot.yml`, `.github/actionlint.yaml`) to `lints` so `check_lint` (`actionlint`) validates them without fanning out to all 7 modules (including Dependabot's weekly `github-actions` bumps to `.github/actions/nix/action.yml`), verifying with `sh/coverage.py` that no module reads any mapped file.
- **Split fixture workspaces:**
  - Create `ffi/fixtures/Cargo.toml` (holding `ffi/fixtures/*` and its own `Cargo.lock`) and `ts/fixtures/Cargo.toml` (holding `ts/fixtures/*` and `ts/fixtures/lang/*` and its own `Cargo.lock`, preserving existing standalone workspaces like `model`, `bindgen`, `encoder`).
  - Shrink root `Cargo.toml` `members` to the 7 real nightly crates (`driver`, `driver/lean`, `driver/pub`, `ffi`, `ffi/extract`, `ffi/ir`, `ts`), keeping shared workspace metadata/lints/profiles consistent across the fixture workspaces.
  - Update `ffi/tests/fixtures.rs`, `ts/tests/fixtures.rs`, `ts/bench/build.ts` (so nightly `just ts bench` passes `--manifest-path` to `ts/fixtures/Cargo.toml` for `codec-fixture` and `task-fixture`), `justfile` (`fix`), `ffi/justfile`, `ts/justfile`, and `sh/dispatch.sh` (`standalone` / `members` detection and `cargo shear`/`cargo sort` checks) so each fixture workspace is linted, formatted, sorted, and selected only for its owning module.
  - Keep member-manifest fan-out intact for the 7 real crates remaining in root `Cargo.toml` (since Cargo still reads every root member manifest when building any of them), and verify with `sh/dispatch.test.py` and `sh/coverage.py` that fixture manifests (`ffi/fixtures/api/Cargo.toml` -> `ffi` only; `ts/fixtures/lang/ints/Cargo.toml` -> `ts` only) stay owner-scoped, `.github/workflows/nightly.yml` and `.github/actions/nix/action.yml` select only `lint`/`quest`, `.github/workflows/bindings.yml` and `std.yml` select `package`, and `just gate` passes cleanly.

## Related

- [Consolidate ts/fixtures/lang/* without regressing #474 isolation](/quest/m0/ts-consolidate-lang-fixtures.md) - further shrinks `ts/fixtures/lang/*` inside `ts/fixtures/`
- [Replace static sh/dispatch.sh regexes with vangod traced dependency dispatch](/quest/m1/vango/traced-ci-dispatch.md) - supersedes hand-maintained `sh/dispatch.sh` regexes once `vangod` tracing lands
