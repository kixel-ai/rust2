# [S] Automate mise.windows.toml pin updates on flake bumps

## Goal

Add `sh/check-mise.py --fix` to update `mise.windows.toml` and `mise.windows.lock` automatically when `flake.lock` bumps move tool pins, so automated `quest` and `nixpkgs` bump PRs pass `check-mise` in the merge queue without manual edits. Non-goal: guessing non-derivable external pins such as Temurin build suffixes or `DRIFTS` when upstream has no matching release tag.

## Plan

Decided 2026-12-06 (maintainer, `/quest-import` on [#1435](https://github.com/kixel-ai/rust2/issues/1435)):

- ✅ Implement `sh/check-mise.py --fix` in `rust2` (with `mise` available so `mise lock --platform windows-x64` runs cleanly) and file [kixel-ai/quest#1462](https://github.com/kixel-ai/quest/issues/1462) so `quest land watch` can invoke a repository bump hook on automated `flake.lock` bump PRs (rejected: `check-mise --fix` here only, relying solely on the merge-queue fixer).

Implementation notes:

- Extend `sh/check-mise.py` with `--fix`: reverse-resolve `quest.rev` from `flake.nix`'s `toolVersions` to its `vX.Y.Z` tag via `git ls-remote --tags`, rewrite plain version pins in `mise.windows.toml`, rewrite `http:` backend versioned URLs (such as `typescript`, `esbuild`, `dotnet`, `clang`, `kotlinx-coroutines`) where the URL is deterministic from the flake version and let `mise` refresh lock checksums (failing loudly on non-derivable external pins such as `python-build-standalone` release dates, Temurin build suffixes, or active `DRIFTS`), and run `MISE_ENV=windows mise lock --platform windows-x64` (selecting the `windows` env explicitly because `.miserc.toml`'s `auto_env = true` loads `mise.windows.toml` automatically only on Windows).
- Ensure `mise` is available to the bump/fixer environment (check whether adding `mise` to `flake.nix`'s lint/dev shell or invoking via `nix shell nixpkgs#mise` is cleaner).
- Add unit tests covering `--fix` (clean update, `quest-cli` tag resolution, and loud refusal on non-derivable pins) and document the command so the merge-queue fixer can use it immediately while [kixel-ai/quest#1462](https://github.com/kixel-ai/quest/issues/1462) lands.

## Closes

- [#1435](https://github.com/kixel-ai/rust2/issues/1435)
