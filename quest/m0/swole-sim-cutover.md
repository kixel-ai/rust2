# [S] Cut over FFI instruction counts from swole's Valgrind pin to SwoleSim

## Goal

Bump `rust2`'s `swole` flake input past [kixel-ai/swole#343](https://github.com/kixel-ai/swole/pull/343), point `RUST2_VALGRIND_INCLUDE` at `rust2`'s own `pkgs.valgrind.dev` (leaving `devShells.sanitize`'s Valgrind Memcheck and Miri untouched), verify `just ffi count run` emits all expected rows for every configured `RUST2_COUNT_LANGS` program (`rust`, `c`, `cpp`, `moq-c`, `python`, `ts-node`) under SwoleSim, and update [.github/workflows/valgrind.yml](/.github/workflows/valgrind.yml) and benchmark comments/docs for SwoleSim's new baseline series.

Non-goals: renaming [.github/workflows/valgrind.yml](/.github/workflows/valgrind.yml), changing which runner owns the bisect workload, altering `devShells.sanitize`'s real Valgrind Memcheck or Miri checks, or rewriting historical stock-Valgrind count tables.

## Plan

- **Flake & headers:**
  - Bump `swole` in [flake.lock](/flake.lock) past [kixel-ai/swole#343](https://github.com/kixel-ai/swole/pull/343) (`b4eb4e3a`; all four parity prerequisites in [kixel-ai/swole#347](https://github.com/kixel-ai/swole/pull/347) — `#348`, `#349`, `#350`, and `#352` — are already merged).
  - Point `devShells.bench`'s `RUST2_VALGRIND_INCLUDE` in [flake.nix](/flake.nix) at `${pkgs.valgrind.dev}/include` instead of `${swole-pkgs.valgrind.dev}/include`. Prefer `rust2`'s pinned `pkgs.valgrind.dev` header (zero new nixpkgs inputs, since `pkgs.valgrind` is already used by `devShells.sanitize`) over vendoring Callgrind client-request inline-asm macros into [ffi/moq/bench/hooks.c](/ffi/moq/bench/hooks.c).
  - Keep `swole-pkgs` lazy (or scoped to `isLinux && isx86_64`, where `swole-pkgs.default` is added to `devShells.bench`) because current `kixel-ai/swole` dropped `x86_64-darwin` from its `eachSystem`.
  - Leave `devShells.sanitize`'s `pkgs.valgrind` (Memcheck) and `miri` checks untouched.
- **Workflow, comments, and docs:**
  - Keep [.github/workflows/valgrind.yml](/.github/workflows/valgrind.yml)'s filename so Kixel Quest bisect dispatch and existing quest references ([nightly-green](/quest/m0/nightly-green/README.md), [nightly-batch](/quest/m3/nightly-batch.md)) keep working; do not combine this migration with changing which runner owns the bisect workload.
  - Preserve the historical stock-Valgrind series from [kixel-ai/rust2#995](https://github.com/kixel-ai/rust2/pull/995) and start a distinct SwoleSim baseline series (documenting the fingerprint boundary in [bench/ffi/README.md](/bench/ffi/README.md)); dated measurement docs ([bench/ffi/rs.md](/bench/ffi/rs.md), [bench/ffi/simd128.md](/bench/ffi/simd128.md)) keep their historical Valgrind wording.
  - Remove stale swole-Valgrind comments in [flake.nix](/flake.nix), [.github/workflows/valgrind.yml](/.github/workflows/valgrind.yml), [bench/ffi/README.md](/bench/ffi/README.md), [ffi/README.md](/ffi/README.md), [ffi/moq/bench/hooks.h](/ffi/moq/bench/hooks.h), and `ffi/moq/bench/export.*` / [ffi/moq/bench/moq-c.c](/ffi/moq/bench/moq-c.c) (including `export.ts`'s `--expose-gc` error string).
- **Report schema readers:**
  - `rust2` currently has zero readers of `swole doctor --json` (`valgrind_cpu_features` -> `sim_cpu_features`) or `swole sim --report` (`skipped_by_valgrind` -> `skipped_by_sim`), so the issue's schema-reader bullet is a verified no-op unless any reader lands first (re-check with `git grep` during implementation).
- **Verification:**
  - Run `nix develop .#bench --command just ffi count run` on `x86_64-linux` across all 6 `RUST2_COUNT_LANGS` programs (`rust`, `c`, `cpp`, `moq-c`, `python`, `ts-node`), confirming that the linked MoQ FFI hooks emit all expected bracketed rows under SwoleSim (not only that they compile).
  - Run a paired-run stability check on the same build under SwoleSim for the 6 `RUST2_COUNT_LANGS` programs and record the refreshed stability measurement in [bench/ffi/README.md](/bench/ffi/README.md).
  - If any runtime hits an unsupported SwoleSim syscall or divergence, file an upstream `kixel-ai/swole` issue and add a `## Waiting` item rather than dropping the runtime from `RUST2_COUNT_LANGS`.

## Waiting

- kixel-ai/swole: [Support chdir in the just launcher](https://github.com/kixel-ai/swole/issues/384) and [run Python and Node past sysinfo and capget](https://github.com/kixel-ai/swole/issues/385). Update only the swole input after the fixes land, verify all six programs through `just ffi count run`, and repeat the paired measurement before finishing.

## Hosts

- linux - `swole sim` counts instructions on x86_64 Linux only

## Closes

- [#1695](https://github.com/kixel-ai/rust2/issues/1695)

## Related

- [Scheduled CI on main passes every run](/quest/m0/nightly-green/README.md) - monitors `valgrind.yml` runs on `main`
- [Run the scheduled suites as one 6-hourly batch](/quest/m3/nightly-batch.md) - references `valgrind.yml` as a reusable workflow
