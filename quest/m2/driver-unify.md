# [M] Unify rustc_private drivers and drop redundant nightly-2026-10-22 pin

## Goal

Consolidate all `rustc_private` drivers in `nightly/` (`rust2-ffi`, `rust2-ts`, `rust2-lite`, `driver/vango`, and new `rust2-pure` / `rust2-wire` / `rust2-cancel` / `driver/vm` drivers) onto `rust2-driver-launch` (`nightly/driver/launch/`) and one shared `Invocation` / MIR-sysroot / rpath / Cargo-wrapper plumbing layer, and remove the redundant third Rust toolchain pin (`nightly-2026-10-22` in `flake.nix:97`) by aligning `bench/build` with `nightly/rust-toolchain.toml`.

Non-goals: merging separate driver binaries into one giant binary, breaking `rust2-ffi`'s stable-crate split ([ffi-split](/quest/m1/ffi-split/README.md)), or changing `nightly/rust-toolchain.toml`'s normal bump cadence.

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ unify `rustc_private` driver launch/sysroot/rpath plumbing across all drivers and drop the third `nightly-2026-10-22` toolchain pin in `flake.nix` so Nix shells, CI caches, and toolchain bumps maintain two toolchains (stable + one nightly) instead of three.

Implementation:
- **Shared driver launch & Cargo-wrapper layer (`nightly/driver/launch/` + `nightly/driver/`):**
  - Audit duplicated Cargo invocation, `RUSTC_WRAPPER` chaining, sysroot discovery/MIR-sysroot caching, `rpath.rs` wiring, and `rustc_driver` callback bootstrapping across `nightly/driver/`, `nightly/driver/lite/`, `nightly/driver/vango/`, `nightly/extract/`, `nightly/ts/`, and any landed `pure`/`wire`/`vm`/`cancel` drivers.
  - Consolidate into one shared API in `rust2-driver-launch` / `rust2-driver` so every new `rustc_private` driver is a thin crate implementing only its analysis/transform callbacks.
- **Drop redundant `nightly-2026-10-22` pin (`flake.nix:97`):**
  - Align `bench/build`'s nightly toolchain in `flake.nix` with `./nightly/rust-toolchain.toml` (adding `rustc-codegen-cranelift-preview` to that single nightly derivation as needed rather than pulling a separate `2026-10-22` toolchain).
  - Document the toolchain alignment boundary in [bench/build/README.md](/bench/build/README.md) so historical `2026-10-22` numbers remain clearly separated from post-alignment baselines.
- Verify all nightly drivers, `just driver`, `just ffi`, `just ts`, and Nix flake checks (`nix flake check`) build and pass cleanly with only two pinned Rust toolchains.
