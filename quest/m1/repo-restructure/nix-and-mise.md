# [M] Modularize flake.nix into nix/*.nix and generate mise.windows.toml

## Goal

Split the 780-line [flake.nix](/flake.nix) into focused `nix/` modules (`nix/packages.nix`, `nix/shells.nix`, `nix/tools.nix`) and generate [mise.windows.toml](/mise.windows.toml) directly from `flake.nix`'s `toolVersions` plus a small Windows-override mapping via `xtask mise --check/--fix`, retiring [sh/check-mise.py](/sh/check-mise.py) and hand-synced dual tool pins while pruning tools dropped by `m0` and `rust2-pack-core`.

Non-goals: replacing Nix on Linux/macOS or replacing Mise on Windows, or changing the `quest/nixpkgs` input follow that keeps `mbx`/`vango` C compiler caches aligned across repositories.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Split `flake.nix` into `nix/*.nix` modules and generate `mise.windows.toml` from `flake.nix` `toolVersions` + a small Windows-override map, replacing hand-edited dual pins and `sh/check-mise.py` (rejected: splitting `flake.nix` only; keeping `flake.nix` and `mise.windows.toml` as-is).

Implementation:
- **Modularize `flake.nix` under `nix/`:**
  - Split `flake.nix` into a concise top-level entrypoint importing `nix/tools.nix` (toolchains, fetched jars/archives, `toolVersions` single source of truth), `nix/packages.nix` (driver/CLI derivations, `rust2-ts-std`, `mise`, `strace`), and `nix/shells.nix` (`devShells.*`).
  - Prune tools no longer used after `m0`, `rust2-pack-core`, and `xtask` (for example `.NET`/Roslyn, `hermes`, `@babel/parser`, and `jq` if no workflow or script still invokes it).
- **Generate `mise.windows.toml` from `toolVersions`:**
  - Replace hand-maintained `mise.windows.toml` edits and `sh/check-mise.py` + `sh/check-mise.test.py` with `xtask mise --check` (verifying `mise.windows.toml` matches the generated output from `nix eval --json .#toolVersions` + a small checked-in `nix/windows-overrides.toml` holding only Windows-specific fields like archive URL templates, Temurin build numbers, and python-build-standalone release dates) and `xtask mise --fix` (regenerating `mise.windows.toml` and refreshing `mise.windows.lock` via `mise lock --platform windows-x64`).
  - Keep `just fix-mise` as a thin alias to `xtask mise --fix`, and update `CONTRIBUTING.md` and `sh/dispatch.sh` lint hooks.
- Verify `nix flake check` / `nix eval .#toolVersions`, `xtask mise --check`, and `just ci` pass cleanly.

## Required

- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - updates flake package paths for the flipped workspace layout
- [Build stable rust2-pack core and replace web_abi.mjs with oxc](/quest/m1/repo-restructure/rust2-pack-core.md) - drops `@babel/parser` from the tool pin set
- [Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask](/quest/m1/repo-restructure/xtask.md) - hosts `xtask mise` and removes retired script tool dependencies
