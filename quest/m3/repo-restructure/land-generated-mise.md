# [S] Regenerate Windows mise pins offline via [land.generated]

## Goal

Wire [mise.windows.toml](/mise.windows.toml) and [mise.windows.lock](/mise.windows.lock) into [quest.toml](/quest.toml)'s `[land.generated]` via a flake-pinned offline `xtask mise --fix --offline` mode consuming [flake.lock](/flake.lock), checked-in Windows overrides, pinned release metadata from `quest`, and the merged tree's existing lock state for unchanged third-party tools, so merge-queue drops from stale `quest` (or other offline-pinned) Windows tool pins regenerate deterministically offline without touching unrelated pins, and hand back cleanly whenever release metadata is missing, a tool lacking pinned offline metadata moves, or inputs conflict.

Non-goals: adding GitHub credentials or live network access (`git ls-remote`, `api.github.com`, `mise-versions`, npm, or PyPI) to the generator sandbox, falling back to "latest" release lookups, regenerating third-party transitive lock graphs in `.mise/locks` (`npm:pyright`, `pypi:mypy`) offline, or replacing Nix on Linux/macOS or Mise on Windows.

## Plan

Decided 2026-12-13 (maintainer, `/quest-import` on [#1790](https://github.com/kixel-ai/rust2/issues/1790)):
- ✅ Pinned metadata + offline `[land.generated]`: file a `kixel-ai/quest` issue ([kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082)) to expose pinned Windows release version/checksum metadata (avoiding live GitHub asset-ID lookups), then wire Windows `mise` pin regeneration into `[land.generated]` after [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md) so queue drops regenerate deterministically offline and hand back cleanly on missing or conflicting inputs (rejected: wiring `[land.generated]` with live uncredentialed network + handback; closing until `--generator` sandbox networking settles).

Scope refinement (verified against `mise.windows.lock` and `.mise/locks`): only `quest` gains pinned offline release metadata here, while the remaining 29 third-party Windows tools in `mise.windows.lock` (aqua/github/http/core/npm/pypi) and the transitive dependency locks in `.mise/locks` (`npm-pyright/aube-lock.yaml`, `pypi-mypy/uv.lock`) have no offline source of truth in `flake.lock`. Therefore `[land.generated]` lists `["mise.windows.toml", "mise.windows.lock"]` alone, keeps `.mise/locks` outside `[land.generated]` `paths` (so conflicts there hand back immediately), preserves unchanged third-party entries from the merged tree's `mise.windows.lock` verbatim as an explicit read-only input, and hands back whenever any non-pinned tool moves.

Implementation:
- **Move `quest` onto pinned archive/checksum metadata:**
  - Switch `quest` off `"github:kixel-ai/quest"` to a pinned `http:quest` archive URL + SHA-256 driven by the upstream `kixel-ai/quest` release metadata ([kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082)), so regenerating `quest`'s Windows pin requires zero GitHub credentials and no live `git ls-remote`, `api.github.com` `url_api`, or `mise-versions` lookups.
- **Add offline regeneration mode without breaking `nix-and-mise`:**
  - Keep [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md)'s online `xtask mise --fix` (aliased by `just fix-mise`) calling `mise lock --platform windows-x64` for developer bumps of third-party tools and `nixpkgs`.
  - Add `xtask mise --fix --offline` for `[land.generated]`, which does **not** invoke `mise lock`:
    - Reads `nix eval --json .#toolVersions` (from `flake.lock`), `nix/windows-overrides.toml`, `quest`'s pinned release metadata, and the merged tree's existing `mise.windows.lock` (plus verifies `.mise/locks` tools `npm:pyright` and `pypi:mypy` did not move).
    - Deterministically renders `mise.windows.toml` and updates only offline-pinned tool entries (`http:quest`) directly in `mise.windows.lock`, preserving all unrelated tool versions, checksums, `url_api`, and formatting verbatim.
    - Fails non-zero without writing partial repairs whenever `quest`'s release metadata is missing or mismatched, whenever any tool lacking pinned offline metadata changed version relative to the existing `mise.windows.lock` (including `nixpkgs` tool bumps or `pyright`/`mypy`), or whenever inputs conflict.
- **Wire `[land.generated]` in [quest.toml](/quest.toml):**
  - Declare `paths = ["mise.windows.toml", "mise.windows.lock"]` and `command = [...]` invoking the flake-pinned `xtask mise --fix --offline` argv.
  - Enable `[land.generated]` only once `xtask mise --fix --offline` deterministically produces both files from the pinned inputs and existing unrelated lock state.
- **Verification:**
  - Credential-free offline replay on the dropped [kixel-ai/rust2#1780](https://github.com/kixel-ai/rust2/pull/1780) `quest` bump:
    - Complete-metadata control regenerates `mise.windows.toml` and `mise.windows.lock` for `http:quest` cleanly while leaving all 29 unrelated tool versions/checksums and `.mise/locks` byte-identical.
    - Missing-metadata, mismatched-checksum, and non-pinned third-party tool bump negative controls fail non-zero and hand back without partial repair.
  - Clean idempotent second run (`xtask mise --check` passes and a repeat `xtask mise --fix --offline` produces no diff).
  - On a Windows host, clean Windows x64 `mise install` installs the exact locked assets from the regenerated files.

## Waiting

- kixel-ai/quest: [kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082) - expose pinned Windows release version and checksum metadata so `xtask mise --fix --offline` can regenerate `quest`'s Windows pin offline without live GitHub API or `mise-versions` lookups; verify the issue is closed and `rust2`'s `quest` flake input is bumped past both that release and [kixel-ai/quest#1978](https://github.com/kixel-ai/quest/pull/1978) (which adds `[land.generated]` support to `quest-land` and `quest.toml` schema validation)
- kixel-ai/dotfiles: the merge-queue host runs `quest-land` with `--generator <sandbox>` configured for `kixel-ai/rust2` (check the queue host service configuration before wiring `[land.generated]` into `quest.toml`)

## Required

- [Modularize flake.nix into nix/*.nix and generate mise.windows.toml](/quest/m3/repo-restructure/nix-and-mise.md) - moves handwritten Windows overrides out of `mise.windows.toml` and introduces flake-pinned `xtask mise --check/--fix`

## Closes

- [#1790](https://github.com/kixel-ai/rust2/issues/1790)
