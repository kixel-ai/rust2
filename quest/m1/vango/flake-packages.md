# [M] Export matched vango and rust2-vm flake packages for downstream vango test --mir

## Goal

Export matched `packages.vango` and `packages.vm` (`rust2-vm`) flake packages with their pinned nightly wired in and default `vango test --mir` resolution bound to the paired VM, verified from a clean downstream workspace for passing `--mir`, borrow-check rejection, and native `vango test`.

Non-goals: prebuilding the host MIR test sysroot in Nix, bundling `rust2-vm` only inside `packages.vango` without a standalone `packages.vm`, loosening [PR #1934](https://github.com/kixel-ai/rust2/pull/1934)'s full-analysis contract, or editing `kixel-ai/quest` directly.

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan matched `packages.vango` + `packages.vm` flake packages with cached offline sysroot — export `packages.vango` and `packages.vm` in `nix/packages.nix`, bind `packages.vango` to its paired `rust2-vm` (e.g. sibling binary / explicit env override with a fail-loud mismatch check instead of ambient `PATH` lookup in `vango/crates/vango/src/mir.rs`), wrap `rust2-vm` with `RUST2_TOOLCHAIN=${tsToolchain}`, and let `test_sysroot` build once offline into the cache from that pinned toolchain rather than prebuilding a Nix test-sysroot derivation, verified from a clean downstream workspace with no `rust2` checkout or global nightly (rejected: prebuilding the host MIR test sysroot in Nix; bundling `rust2-vm` only inside `packages.vango` without a standalone `packages.vm`).

- **Flake packages (`nix/packages.nix`):**
  - Export `packages.vm` (`rust2-vm`, built on `tsToolchain` with `rpath` to `${tsToolchain}/lib` and `driverLibs`, wrapped with `--set-default RUST2_TOOLCHAIN ${tsToolchain}`) so `launch::sysroot::test_sysroot("rust2-vm", host)` in `nightly/driver/launch/src/sysroot.rs` builds the host MIR test sysroot once offline into the user cache from the pinned toolchain's vendored `rust-src`.
  - Export `packages.vango` (built on `toolchain` from `stableSrc`) paired with the exact `packages.vm` derivation (e.g., sibling binary or explicit default env pointing to `${packages.vm}/bin/rust2-vm`).
- **Paired VM resolution (`vango/crates/vango/src/mir.rs`):**
  - Replace ambient `PATH`-first lookup in `Driver::find` with paired resolution (explicit override env var if set, else the paired/sibling `rust2-vm` binary shipped with `vango`, falling back to `PATH` only for uninstalled local dev builds if explicitly appropriate) and fail loudly with a clear error on missing or mismatched `rust2-vm` versions/toolchains rather than silently running an unrelated `rust2-vm` from `PATH`.
  - Preserve [PR #1934](https://github.com/kixel-ai/rust2/pull/1934)'s full-analysis contract (no `--yolo` or unchecked execution).
- **Clean downstream verification:** build `.#vango` and `.#vm` and test from an isolated temporary Cargo workspace with neither a `rust2` checkout, `RUST2_TOOLCHAIN`/`RUST2_SYSROOT` env vars, nor a global nightly on `PATH`:
  1. Passing `vango test --mir` (confirming `tier=mir` and offline cached `test_sysroot` creation/reuse).
  2. Borrow-check error rejected before execution.
  3. Default native `vango test`.
  4. Fail-loud rejection when pointed at a mismatched `rust2-vm`.

## Hosts

- nix - builds and verifies `packages.vango` and `packages.vm` flake outputs

## Related

- [kixel-ai/quest#1717](https://github.com/kixel-ai/quest/issues/1717) - downstream `vango test --mir` inner-loop guidance (`quest/m2/vango-inner-loop.md`) unblocked once these flake packages ship

## Closes

- [#1995](https://github.com/kixel-ai/rust2/issues/1995)
