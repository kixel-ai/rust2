# [M] Decouple flake.nix dev shells, stable toolchain pin, and CI dispatch

## Goal

Move the repository's default stable Rust toolchain pin out of `kla/rust-toolchain.toml` into a root-owned location (keeping `kla`, `release`, and `ffi/runtime/std` synchronized and checked), split `flake.nix` into focused per-project dev shells so working on `kla`, `release`, or a single FFI language crate does not pull all 10 language ecosystems, and tighten `sh/dispatch.sh` so unrelated module edits stop triggering all five CI modules.

Non-goals: moving `kla` into its own repository yet or changing the nightly `rustc_private` pin policy in [nightly-bump](/quest/m0/nightly-bump.md).

## Plan

Culprit PR: [kixel-ai/rust2#1300](https://github.com/kixel-ai/rust2/pull/1300) (anchored `flake.nix` stable toolchain in `./kla/rust-toolchain.toml`).

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ include Nix/toolchain and dispatch decoupling in `m1` so `kla`, `release`, and the split FFI crates ([ffi-split](/quest/m1/ffi-split/README.md)) stop paying the 10-language mega-shell and cross-module CI tax (rejected: leaving Nix/flake coupling unchanged).

- **Stable toolchain pin (`flake.nix`, `rust-toolchain*.toml`):** Move the canonical stable toolchain version out of `kla/rust-toolchain.toml` (e.g. a dedicated root file or Nix flake constant checked against `kla/rust-toolchain.toml`, `release/rust-toolchain.toml`, and `ffi/runtime/std/rust-toolchain.toml` in `just check`), so graduating `kla` later breaks nothing and touching `kla/` no longer invalidates every module.
- **Focused per-project dev shells (`flake.nix`):** Add lightweight dev shells (`devShells.kla`, `devShells.release`, `devShells.ts`, plus per-language shells as [ffi-split](/quest/m1/ffi-split/README.md) lands) beside `devShells.default`, and evaluate decoupling `nixpkgs` from `quest/nixpkgs` (or documenting the tradeoff) so `quest` CLI bumps do not force full 10-language rebuilds unnecessarily.
- **Accurate CI dispatch (`sh/dispatch.sh`, `justfile`):** Stop loading every module's `justfile` / `ts/fixtures/model/Cargo.toml` unconditionally at parse time in ways that make edits to `kla/justfile` or `ts`'s `moq` pin trigger `release`, `kla`, `driver`, `ffi`, and `ts` simultaneously.
- Verify with `sh/dispatch.sh` unit/dry-run tests and `nix flake check`.

## Related

- [Split rust2-ffi into stable per-language crates](/quest/m1/ffi-split/README.md) - pairs with focused per-language dev shells and CI selection
