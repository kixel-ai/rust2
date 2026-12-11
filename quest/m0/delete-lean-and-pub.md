# [M] Delete rust2-lean and rust2-pub drivers

## Goal

Remove `rust2-lean` (`driver/lean/`) and `rust2-pub` (`driver/pub/`) from the repository, workspace, Nix flake, dispatch map, nightly CI, and documentation so the repository stops paying nightly `rustc_private` upkeep and Lean toolchain closure costs for unused drivers.

Non-goals: modifying the shared `driver/` front end used by `rust2-ffi` and `rust2-ts`, or changing `kla` or `rust2-release`.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` portfolio audit):
- ✅ Delete `rust2-lean` (`driver/lean/`, `.#lean` shell, and all `m2/lean-*` quests) because our own comparison in `driver/lean/README.md` showed Verus proved both `options_rank_below` and `WithinCredit` faster with zero extraction and `moq`/`kio` already use Verus + `kla` (rejected: freezing `driver/lean/` in tree; keeping `m2/lean-*` as planned).
- ✅ Delete `rust2-pub` (`driver/pub/`) because it has minimal ongoing use and breaks on 6-week nightly bumps, deliberately dropping the workspace over-broad-`pub` narrowing audit capability and `nix run github:kixel-ai/rust2#pub` entry point (rejected: keeping `driver/pub/` frozen or actively maintained).

Implementation:
- Delete `driver/lean/` and `driver/pub/` completely.
- Remove the `Lean` route from `bench/generation/run.py` (which reads `driver/lean/compare/moq.sh` at class definition time before `--route` parsing).
- Remove `driver/lean` and `driver/pub` from root `Cargo.toml` (`members`, `[profile.dev.package.*]`), `driver/justfile`, `justfile`, `flake.nix` (`.#lean` devShell, Lean packages/checks, driver packages), `sh/dispatch.sh` (`lean`, `pub` lanes and path rules), `sh/coverage.py` (if referenced), `.github/workflows/nightly.yml` (Lean/pub steps), `README.md`, and `AGENTS.md`.
- Update `Cargo.lock` (`cargo check --workspace` or `cargo update --workspace`) and verify `just ci` passes cleanly with zero dead references.

## Closes

- [#1533](https://github.com/kixel-ai/rust2/issues/1533)
- [#1534](https://github.com/kixel-ai/rust2/issues/1534)
