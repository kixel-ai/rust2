# [S] Regenerate Windows mise pins offline via [land.generated]

## Goal

Wire fully derived [mise.windows.toml](/mise.windows.toml), [mise.windows.lock](/mise.windows.lock), and `.mise/locks` into [quest.toml](/quest.toml)'s `[land.generated]` via a flake-pinned, offline `xtask mise --fix` command consuming [flake.lock](/flake.lock), checked-in Windows overrides, and pinned release metadata from `quest`, so merge-queue drops from stale Windows tool pins regenerate deterministically without touching unrelated pins and hand back cleanly whenever release metadata is missing or inputs conflict.

Non-goals: adding GitHub credentials or live network access (`git ls-remote`, `api.github.com`, `mise-versions`) to the generator sandbox, falling back to "latest" release lookups, or replacing Nix on Linux/macOS or Mise on Windows.

## Plan

Decided 2026-12-13 (maintainer, `/quest-import` on [#1790](https://github.com/kixel-ai/rust2/issues/1790)):
- ✅ Pinned metadata + offline `[land.generated]`: file a `kixel-ai/quest` issue ([kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082)) to expose pinned Windows release version/checksum metadata (avoiding live GitHub asset-ID lookups), then wire derived `mise.windows.toml`, `mise.windows.lock`, and `.mise/locks` into `[land.generated]` after [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md) so queue drops regenerate deterministically offline and hand back cleanly on missing or conflicting inputs (rejected: wiring `[land.generated]` with live uncredentialed network + handback; closing until `--generator` sandbox networking settles).

Implementation:
- **Move `quest` onto pinned archive/checksum metadata:**
  - Switch `quest` off `"github:kixel-ai/quest"` to a pinned `http:` archive URL + SHA-256 driven by the upstream `kixel-ai/quest` release metadata ([kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082)), so regeneration requires zero GitHub credentials and no live `git ls-remote`, `api.github.com` `url_api`, or `mise-versions` lookups.
  - Keep `flake.lock` and the checked-in Windows overrides (`nix/windows-overrides.toml` from [nix-and-mise](/quest/m3/repo-restructure/nix-and-mise.md)) as the sole inputs, and fail loudly without writing partial repairs whenever release metadata is missing or inputs conflict.
- **Wire `[land.generated]` in [quest.toml](/quest.toml):**
  - Include all three derived Windows outputs in `[land.generated]` `paths`: `["mise.windows.toml", "mise.windows.lock", ".mise/locks"]` (covering `npm-pyright` and `pypi-mypy` lock state under `.mise/locks`).
  - Configure `[land.generated]` `command` to invoke the flake-pinned, offline `xtask mise --fix` argv.
  - Declare the files generated together only once the command deterministically produces all three outputs from the pinned inputs alone.
- **Verification:**
  - Credential-free offline replay on the dropped [kixel-ai/rust2#1780](https://github.com/kixel-ai/rust2/pull/1780) `quest` bump:
    - Complete-metadata control regenerates the `quest` pin and lock entries cleanly while leaving all unrelated tool versions and checksums unchanged.
    - Missing-metadata and mismatched-checksum controls fail non-zero and hand back without partial repair.
  - Clean idempotent second run (`xtask mise --check` passes and a repeat regeneration produces no diff).
  - Clean Windows x64 `mise install` installs the exact locked assets from the regenerated files.

## Waiting

- kixel-ai/quest: [kixel-ai/quest#2082](https://github.com/kixel-ai/quest/issues/2082) - expose pinned Windows release version and checksum metadata so `xtask mise --fix` can regenerate Windows pins offline without live GitHub API or `mise-versions` lookups; verify the issue is closed and `rust2`'s `quest` flake input is bumped past both that release and [kixel-ai/quest#1978](https://github.com/kixel-ai/quest/pull/1978) (which adds `[land.generated]` to `quest.toml`)
- kixel-ai/dotfiles: the merge-queue host runs `quest-land` with `--generator <sandbox>` configured for `kixel-ai/rust2` (check the queue host service configuration before wiring `[land.generated]` into `quest.toml`)

## Required

- [Modularize flake.nix into nix/*.nix and generate mise.windows.toml](/quest/m3/repo-restructure/nix-and-mise.md) - moves handwritten Windows overrides out of `mise.windows.toml` and introduces flake-pinned `xtask mise --check/--fix`

## Closes

- [#1790](https://github.com/kixel-ai/rust2/issues/1790)
