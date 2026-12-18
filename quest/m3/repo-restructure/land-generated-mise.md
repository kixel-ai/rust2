# [S] Regenerate the Windows mise config offline via [land.generated]

## Goal

Let the merge queue repair a stale [mise.windows.toml](/mise.windows.toml) offline
from the merged flake and [Windows overrides](/nix/windows-overrides.toml).
Preserve every locked asset and hand back changes that need a relock.

## Plan

✅ Decided 2026-12-17 by the maintainer: use host-installed Quest on Windows and
regenerate only the mise config offline (rejected: keeping a repository Quest pin
with separate offline metadata).
This revises the [December 13 plan](https://github.com/kixel-ai/rust2/issues/1790)
to obtain release metadata from Quest. [Upstream declined that metadata](https://github.com/kixel-ai/quest/issues/2082)
and the [pinned Quest](/flake.lock) already supports [generator declarations](https://github.com/kixel-ai/quest/pull/1978).

- Keep `quest-cli` in `toolVersions`'s `packages` map in [nix/tools.nix](/nix/tools.nix)
  (removing only the `quest-cli = quest.rev` override) so the default-shell coverage
  assertion stays intact, move `quest-cli` from `[pins]` to `[unpinned]` in
  [nix/windows-overrides.toml](/nix/windows-overrides.toml), and remove the Windows
  Quest pin from both mise files. Drop the release-tag lookup in [xtask](/xtask/src/mise.rs) and document
  the host prerequisite. Keep `just fix-mise` for online tool and lock updates.
- In [quest.toml](/quest.toml), set `[land.generated]` paths to
  `["mise.windows.toml"]` and run the flake-pinned `xtask mise --fix --offline`.
  Read the locked flake's `toolVersions` and overrides without credentials, network
  access or `mise lock`. Treat [mise.windows.lock](/mise.windows.lock) and
  `.mise/locks` as inputs. Hand back conflicts and any pin or asset change the
  locks cannot verify before writing anything.
- Replay a stale config offline. Verify `xtask mise --check` passes, a second run
  changes nothing and all locks stay byte-identical. A Quest-only update should
  leave mise untouched. A tool bump lacking matching lock data must fail without
  partial edits. Check a clean Windows x64 install and `mise exec -- quest gate just ci`.

## Waiting

- kixel-ai/dotfiles: Enable the generator sandbox for rust2 before wiring `[land.generated]`. Verify that the running `quest-land-rust2.service` on `azure-x64` passes `--generator <sandbox>` to `quest-land`.

## Closes

- [#1790](https://github.com/kixel-ai/rust2/issues/1790)
