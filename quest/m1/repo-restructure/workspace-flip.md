# [L] Flip root workspace to stable, isolate nightly/, and extract step/

## Goal

Flip the repository's root `Cargo.toml` and `rust-toolchain.toml` to stable Rust (holding `kla/`, `release/`, `ffi/ir/`, `ffi/std/`, `step/`, and future stable `ffi/*`, `vango/`, and `xtask/` crates under one lockfile and one stable toolchain pin), move all `rustc_private` crates (`driver`, `extract`, `ts`, and temporarily the remaining `ffi` umbrella until `ffi-split` completes) into a single `nightly/` workspace with `nightly/rust-toolchain.toml`, extract `ffi/tests/fixtures/step.rs` into the shared top-level `step/` crate, and delete `sh/check-toolchains.py` and duplicate stable `rust-toolchain.toml` files.

Non-goals: splitting `ffi/src/` backends into per-language crates (owned by [ffi-split](/quest/m1/ffi-split/README.md)), moving `ffi/runtime/go/std` (already tagged at `ffi/runtime/go/std/v1.0.0` for `rust2.kixel.ai/std`), or replacing `justfile`/`sh/*` orchestration (owned by [xtask](/quest/m1/repo-restructure/xtask.md)).

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Flip root `Cargo.toml` to the stable workspace and isolate nightly `rustc_private` crates in `nightly/` (rejected: keeping root nightly with a sibling `stable/` workspace; keeping separate workspaces per project).
- ✅ Keep `kla/` and `release/` in `rust2` as top-level members of the root stable workspace (rejected: spinning `kla` and/or `rust2-release` out to separate repos now; moving them under `tools/`).
- ✅ Use top-level project directories without a `crates/` wrapper (`ffi/{ir,std,...}`, `nightly/{driver,extract,ts}`, `kla/`, `release/`, `step/`), keeping `ffi/runtime/go/std` untouched here so `v1.0.0` stays intact until `rust2-go` migrates `v2` via `std/v2.html` (rejected: `crates/` wrapper; flat root with every FFI crate at top level).
- ✅ Gate [ffi-split](/quest/m1/ffi-split/README.md) behind this flip right after `m0` cuts land so `ffi-split` places every new crate directly in its final stable home without moving crates twice, keeping `ffi/release/package.py` on path-only updates during `ffi-split` (rejected: running `ffi-split` first on the old layout; also gating `ffi-split` on `rust2-pack-core`).

Implementation:
- **Stable root workspace (`Cargo.toml` + `rust-toolchain.toml`):**
  - Rename `rust-toolchain-stable.toml` to root `rust-toolchain.toml` and move the nightly `rust-toolchain.toml` to `nightly/rust-toolchain.toml`.
  - Delete `kla/rust-toolchain.toml`, `kla/Cargo.lock`, `release/rust-toolchain.toml`, `release/Cargo.lock`, `ffi/runtime/std/rust-toolchain.toml`, `ffi/runtime/std/Cargo.lock`, and `sh/check-toolchains.py` (only two toolchain pins remain: root stable and `nightly/`).
  - Move `ffi/runtime/std/` to `ffi/std/` and add `ffi/ir`, `ffi/std`, `kla`, `release`, and `step` as members of root `Cargo.toml` (sharing `[workspace.package]` and `[workspace.lints.clippy]`). Because `rust2-std` no longer carries an inner `rust-toolchain.toml`, bumping stable Rust no longer forces a `rust2-std` crate version bump.
  - Because removing `rust-toolchain.toml` and updating `Cargo.toml` (`Cargo.toml.orig`) changes what `cargo package` ships for `ffi/std` and `kla`, check `origin/release` and bump their patch versions if `origin/release` already holds their current versions (otherwise `sh/frozen.py` refuses packaged changes under a frozen version). Also update `sh/frozen.py` (and `ffi/release/std.py` / `sh/cut.py`) so `ffi/std` compares against `origin/release`'s `ffi/runtime/std` path until `release` advances past the move, ensuring freeze checks never misclassify the moved crate as new.
- **Nightly workspace (`nightly/`):**
  - Move `driver/` to `nightly/driver/`, `ffi/extract/` to `nightly/extract/`, and `ts/` to `nightly/ts/`.
  - Create `nightly/Cargo.toml` holding `nightly/driver`, `nightly/extract`, `nightly/ts`, and (temporarily until `ffi-split` retires the monolith) `../ffi` and the `ffi-tests` package from [ffi-tests-package](/quest/m0/ffi-tests-package.md), referencing `../ffi/ir` by path and preserving the `[profile.dev.package.*]` `opt-level = 3` settings. Set `exclude = ["ffi", "nightly"]` in root `Cargo.toml` and `package.workspace = "../nightly"` on the temporary nightly members under `ffi/` so Cargo does not reject them as members of the root workspace.
  - Because `rustup` resolves `rust-toolchain.toml` from the current working directory rather than `--manifest-path`, ensure every nightly Cargo invocation (including `ffi/fixtures/` and recipes in `justfile`, sub-justfiles, `sh/dispatch.sh`, CI workflows, and later `xtask`) either runs with `nightly/` as its working directory or sets `RUSTUP_TOOLCHAIN` from `nightly/rust-toolchain.toml` (with Nix shells continuing to supply `RUST2_TS_TOOLCHAIN`). Update the toolchain-file reads in `ffi/tests/fixtures.rs` (`rust-toolchain.toml` -> `nightly/rust-toolchain.toml` for the export cache key, and `rust-toolchain-stable.toml` -> `rust-toolchain.toml` for `stable_rustc()`), and remove the `check_ffi` `RUSTUP_TOOLCHAIN` workaround for `rust2-ir` in `sh/dispatch.sh` since `rust2-ir` now builds natively in the root stable workspace.
- **Shared `step/` crate:**
  - Extract `ffi/tests/fixtures/step.rs` into top-level `step/` (`rust2-step`, pure stable Rust) and use it as a dev-dependency from both `ffi-tests` and `nightly/ts` (`nightly/ts/tests/fixtures.rs`), deleting the `#[path = "../../ffi/tests/fixtures/step.rs"]` reach-in and its special rule in `sh/dispatch.sh`.
- **Update references across build, Nix, quests, and CI:**
  - Update `flake.nix` (`workspaceSrc`, `workspaceStubs`, `packages.{ts,ffi,release}`, `RUST2_TS_TOOLCHAIN` reading `nightly/rust-toolchain.toml`, `rust2-ts-std` reading `nightly/ts/src/profile.toml`), `justfile`, sub-justfiles, `sh/dispatch.sh`, `sh/coverage.py`, `sh/canary.sh`, `.github/workflows/*.yml`, `README.md`, `AGENTS.md`, and active quests that name the root nightly (`quest/m0/nightly-bump.md`, `quest/m2/driver-launcher-sysroot.md`, `quest/m2/ts-release/README.md`).
  - Verify `just ci` and `quest check` pass cleanly across both workspaces (and `sh/frozen.py` still catches edits to `ffi/std` and `kla`).

## Required

- [Delete rust2-lean and rust2-pub drivers](/quest/m0/delete-lean-and-pub.md) - avoids moving deleted drivers into `nightly/`
- [Delete C#/Unity and React Native targets from rust2-ffi](/quest/m0/delete-unused-ffi-targets.md) - avoids relocating deleted targets
- [Move rust2-ffi's integration tests into their own package](/quest/m0/ffi-tests-package.md) - lands the separated test package before relocating workspace manifests

## Related

- [Warm foreign compiler daemons and cross-worktree action CAS in vangod](/quest/m1/vango/foreign-actions.md) - backs `step/` with `vango exec` foreign actions
- [Shared driver launcher, setup subcommand, and user-cached MIR sysroot](/quest/m2/driver-launcher-sysroot.md) - operates on `nightly/driver` and `nightly/ts` after this move
