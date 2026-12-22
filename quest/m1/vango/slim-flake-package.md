# [S] Slim vango's Nix flake package

## Goal

The flake's `vango` package carries no Rust toolchain, `vango test --mir` works by adding the existing `vm` package, and a build check keeps toolchain references out.

Non-goal: publishing missing binary caches.

## Plan

Decided 2026-12-21 (maintainer, `/quest-import`): ✅ Slim the default `vango` package so it carries no Rust toolchains; `vango test --mir` uses the existing separate `vm` package on `PATH` (rejected: keeping `vango` full and adding a separate slim package; leaving toolchains bundled).

[PR #2068](https://github.com/kixel-ai/rust2/pull/2068) linked `${vm}/bin/rust2-vm` into `packages.vango` at `nix/packages.nix:266`, pulling the nightly toolchain closure into every `packages.vango` consumer even though `packages.vm` is already exported separately at `nix/packages.nix:343`.

- **Decouple `vango` from `vm` (`nix/packages.nix`):** remove the `postInstall` symlink to `${vm}/bin/rust2-vm` in `packages.vango`. `vango/crates/vango/src/mir.rs:81-94` already falls back to `rust2-vm` on `PATH` and its missing-VM error already explains how to provide it.
- **Eliminate Rust toolchain store references:** strip or avoid Rust toolchain store paths embedded in the `vango` output (debug/source paths from `rustc`/stdlib — a debug build carried 122 stdlib source paths) and enforce that `packages.vango`'s closure contains no Rust toolchain references (e.g. via `disallowedRequisites` in the Nix derivation and/or a closure check in `sh/vango-packages.sh`).
- **Update package smoke test (`sh/vango-packages.sh`, run by `.github/workflows/nightly.yml:149`):** replace the paired `libexec/rust2-vm` check with assertions that:
  1. `packages.vango`'s Nix closure has no Rust toolchain references.
  2. `vango test --no-cache` runs cleanly with only `packages.vango` on `PATH`, and `vango test --mir` fails clearly when `rust2-vm` is absent.
  3. `vango test --no-cache --mir` (cold/warm sysroot, mismatch rejection, borrow-check rejection) succeeds when both `packages.vango` and `packages.vm` are on `PATH`.

## Hosts

- nix - builds `packages.vango` and `packages.vm` and verifies the Nix closure

## Related

- [moq-dev/moq#12863](https://github.com/moq-dev/moq/pull/12863) - downstream workaround in `moq` that can be removed once `packages.vango` is slim

## Closes

- [#2103](https://github.com/kixel-ai/rust2/issues/2103)
