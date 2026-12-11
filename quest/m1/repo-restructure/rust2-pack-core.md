# [L] Build stable rust2-pack library core and replace web_abi.mjs with oxc

## Goal

Create the stable `ffi/pack/` (`rust2-pack`) library crate in the root workspace holding the target-agnostic binding-release and std-package core (Cargo metadata inspection, `api.json` baseline/changelog diffing, static-library symbol hiding via `llvm-objcopy`, archive/checksum/size verification, `std.json` + `abi.txt` freeze/semver checks replacing `ffi/release/std.py`, and an `oxc`-based `.d.ts` ABI checker replacing `ffi/release/web_abi.mjs` and dropping `@babel/parser` from `flake.nix` and `mise.windows.toml`), plus a small standalone std-check binary (or `rust2-pack-std` bin target) that takes over `std.py` and `web_abi.mjs`'s callers immediately while defining the `TargetPackager` trait that [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md) implements across the split `ffi/<target>/` crates.

Non-goals: gating [ffi-split](/quest/m1/ffi-split/README.md) on packaging work, porting individual target packagers before `ffi-split` creates their crates (owned by [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md)), rewriting PEP 517 `ffi/release/backend.py` out of Python (pip requires Python inside sdists), or deleting `ffi/release/package.py` before [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md) migrates all 8 targets and their callers.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` and PR #1602 review in `rust2`):
- ✅ Port `ffi/release/package.py`, `ffi/release/std.py`, and `ffi/release/web_abi.mjs` into Rust (`ffi/pack/` library + per-target crates + a CLI binary package above the target crates), keeping only the small PEP 517 `backend.py` shim in Python (rejected: keeping a Python packager split per target; only replacing `web_abi.mjs`; putting the all-targets CLI binary inside `ffi/pack/` itself, which creates a Cargo package dependency cycle).
- ✅ Decouple from [ffi-split](/quest/m1/ffi-split/README.md) so `ffi-split` and `rust2-pack-core` can proceed independently after [workspace-flip](/quest/m1/repo-restructure/workspace-flip.md), and [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md) plugs all 8 target packagers in once both finish.

Implementation:
- **Keep `ffi/pack/` acyclic as a library crate (plus target-agnostic std/ABI checker):**
  - Target crates (`ffi/{c,cpp,swift,go,py,kt,wasm,node}`) depend on `ffi/pack/` to implement its `TargetPackager` trait; `ffi/pack/` never depends on any target crate. The full multi-target `rust2-pack` CLI binary lives in a separate caller package above the target crates (wired in [rust2-pack-targets](/quest/m1/repo-restructure/rust2-pack-targets.md)).
- **Replace `ffi/release/web_abi.mjs` with `oxc`:**
  - Implement the `.d.ts` backward-compatibility check generator in `ffi/pack/` using `oxc` (already in the workspace for `rust2-ffi`), matching `ffi/release/web_abi.mjs`'s exact checks and verifying parity on existing `test_package.py` / `api_web_package` cases.
  - Switch `sh/dispatch.sh`'s `test_package_std` / `package.py std --check` Web ABI probe onto the Rust checker in the same PR, then delete `ffi/release/web_abi.mjs` and remove `babel-parser` / `BABEL_PARSER` from `flake.nix`, `mise.windows.toml`, `mise.windows.lock`, and `sh/check-mise.py`.
- **Port `ffi/release/std.py` and shared `package.py` core into `ffi/pack/`:**
  - Port `std.py`'s `abi.txt` freeze verification and multi-target `cargo-semver-checks` runner (including an exit-0 JSON mode compatible with `rust2-release`'s `[workspace.metadata.release].check` hook for [release-multi-workspace](/quest/m2/release-multi-workspace.md)). Migrate `sh/dispatch.sh` and `.github/workflows/std.yml`'s crate job (preserving that job until [verify-first-release-cut](/quest/m3/verify-first-release-cut.md)) onto the Rust std checker in the same PR, then delete `ffi/release/std.py` and `ffi/release/test_std.py` once Rust unit/integration tests cover every verdict case.
  - Implement the shared target-agnostic binding-release primitives over `rust2-ir`, `serde_json`, `semver`, `tar`/`flate2`/`zip`, and `sha2`: `facts` / tag / release-branch pin validation, GitHub release `api.json` baseline discovery and `changes.md` generation, deterministic archive writing, `llvm-objcopy` symbol hiding and dual-archive link verification, package size tables/limits, `std.json` + `origin/release` freeze checking, and the `TargetPackager` trait.
- Verify all `test_std` and `web_abi` regression cases fail on deliberate ABI breaks and pass under `just ci`.

## Required

- [Trim low-ROI extras from ffi/release packaging and bindings.yml](/quest/m0/trim-ffi-release-extras.md) - avoids porting dropped `cp315-abi3t`, CPS, and extra sdist jobs
- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - places `ffi/pack/` directly in the root stable workspace

## Related

- [Port all 8 FFI target packagers to Rust and retire package.py](/quest/m1/repo-restructure/rust2-pack-targets.md) - implements `TargetPackager` across all 8 split crates and wires the multi-target CLI above them
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/release-multi-workspace.md) - consumes `rust2-pack`'s std check hook
