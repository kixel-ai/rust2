# [M] Unify rustc_private driver plumbing and shared MIR reachability walker

## Goal

Consolidate existing `rustc_private` drivers in `nightly/` (`rust2-ffi`, `rust2-ts`, `rust2-lite`, `nightly/extract/src/driver.rs`, `driver/vango`) onto `rust2-driver` / `rust2-driver-launch` (`nightly/driver/launch/`), and extract the monomorphized whole-program MIR reachability walker from `nightly/extract/src/wasm.rs` into a shared parameterized API in `nightly/driver/` so upcoming drivers (`rust-pure`, `mir-vm`) reuse one walker and routine 6-week nightly bumps ([nightly-bump](/quest/m0/nightly-bump.md)) port one implementation instead of several.

Non-goals: removing `flake.nix:94-99`'s separate `nightly-2026-10-22` pin for `devShells.build-bench` (deliberately kept separate from `nightly/rust-toolchain.toml` per [nightly-bump](/quest/m0/nightly-bump.md) and [tpde](/quest/m3/tpde.md) so routine driver bumps do not reset benchmark baselines or break `rustc-codegen-cranelift-preview`), merging separate driver binaries into one giant binary, or breaking `rust2-ffi`'s stable-crate split ([ffi-split](/quest/m1/ffi-split/README.md)).

## Plan

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`, tightened in PR review): ✅ unify `rustc_private` driver launch/sysroot/rpath plumbing and extract a shared parameterized MIR reachability walker across drivers while keeping `devShells.build-bench`'s separate `nightly-2026-10-22` corpus pin intact (rejected: coupling `devShells.build-bench` to `nightly/rust-toolchain.toml`, which resets `bench/build` baselines on every 6-week driver bump).

Implementation:
- **Shared driver launch & Cargo-wrapper layer (`nightly/driver/launch/` + `nightly/driver/`):**
  - Audit duplicated Cargo invocation, `RUSTC_WRAPPER` chaining, sysroot discovery/MIR-sysroot caching, `rpath.rs` wiring, and `rustc_driver` callback bootstrapping across existing drivers (`nightly/driver/`, `nightly/driver/lite/`, `nightly/driver/vango/`, `nightly/extract/src/driver.rs`, `nightly/ts/`).
  - Consolidate into one shared API in `rust2-driver-launch` / `rust2-driver` so every `rustc_private` driver is a thin crate implementing only its analysis/transform callbacks (upcoming drivers such as `rust-pure`, `rust-wire`, `rust-cancel`, and `mir-vm` adopt it directly in their own quests).
- **Shared parameterized whole-program MIR reachability walker (`nightly/driver/`):**
  - Extract the monomorphized MIR reachability traversal (`mir_body` + trait/`dyn`/closure/vtable/drop-glue/static expansion over the MIR sysroot) currently living in `nightly/extract/src/wasm.rs` into a shared parameterized walker in `nightly/driver/` and migrate `wasm.rs` onto it so `rust-pure` and `mir-vm` build directly on it without duplicating traversal code.
- Verify all nightly drivers, `just driver`, `just ffi`, `just ts`, and Nix flake checks (`nix flake check`) build and pass cleanly.
