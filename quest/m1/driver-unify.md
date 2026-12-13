# [M] Unify rustc_private driver plumbing and shared MIR reachability walker

## Goal

Consolidate all `rustc_private` drivers in `nightly/` (`rust2-ffi`, `rust2-ts`, `rust2-lite`, `driver/vango`, and new `rust2-pure` / `rust2-wire` / `rust2-cancel` / `driver/vm` drivers) onto `rust2-driver-launch` (`nightly/driver/launch/`) and one shared `Invocation` / MIR-sysroot / rpath / Cargo-wrapper plumbing layer, plus one shared parameterized whole-program MIR reachability walker in `nightly/driver/` reused by `nightly/extract/src/wasm.rs`, `rust-pure`, and `mir-vm` so routine 6-week nightly bumps ([nightly-bump](/quest/m0/nightly-bump.md)) port one walker instead of three.

Non-goals: removing `flake.nix:94-99`'s separate `nightly-2026-10-22` pin for `devShells.build-bench` (deliberately kept separate from `nightly/rust-toolchain.toml` per [nightly-bump](/quest/m0/nightly-bump.md) and [tpde](/quest/m3/tpde.md) so routine driver bumps do not reset benchmark baselines or break `rustc-codegen-cranelift-preview`), merging separate driver binaries into one giant binary, or breaking `rust2-ffi`'s stable-crate split ([ffi-split](/quest/m1/ffi-split/README.md)).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review): ✅ unify `rustc_private` driver launch/sysroot/rpath plumbing and extract a shared parameterized MIR reachability walker across drivers while keeping `devShells.build-bench`'s separate `nightly-2026-10-22` corpus pin intact (rejected: coupling `devShells.build-bench` to `nightly/rust-toolchain.toml`, which resets `bench/build` baselines on every 6-week driver bump).

Implementation:
- **Shared driver launch & Cargo-wrapper layer (`nightly/driver/launch/` + `nightly/driver/`):**
  - Audit duplicated Cargo invocation, `RUSTC_WRAPPER` chaining, sysroot discovery/MIR-sysroot caching, `rpath.rs` wiring, and `rustc_driver` callback bootstrapping across `nightly/driver/`, `nightly/driver/lite/`, `nightly/driver/vango/`, `nightly/extract/`, `nightly/ts/`, and any landed `pure`/`wire`/`vm`/`cancel` drivers.
  - Consolidate into one shared API in `rust2-driver-launch` / `rust2-driver` so every `rustc_private` driver is a thin crate implementing only its analysis/transform callbacks.
- **Shared parameterized whole-program MIR reachability walker (`nightly/driver/`):**
  - Extract the monomorphized MIR reachability traversal (`mir_body` + trait/`dyn`/closure/vtable/drop-glue/static expansion over the MIR sysroot) currently living in `nightly/extract/src/wasm.rs` into a shared parameterized walker in `nightly/driver/` so `rust2-extract` (`wasm.rs`), `rust-pure`, and `mir-vm` share one `rustc_private` implementation across nightly bumps.
- Verify all nightly drivers, `just driver`, `just ffi`, `just ts`, and Nix flake checks (`nix flake check`) build and pass cleanly.
