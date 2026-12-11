# [L] Build stable rust2-pack core and replace web_abi.mjs with oxc

## Goal

Create the stable `ffi/pack/` (`rust2-pack`) crate in the root workspace holding the target-agnostic binding-release and std-package machinery (Cargo metadata inspection, `api.json` baseline/changelog diffing, static-library symbol hiding via `llvm-objcopy`, archive/checksum/size verification, `std.json` + `abi.txt` freeze/semver checks replacing `ffi/release/std.py`, and an `oxc`-based `.d.ts` ABI checker replacing `ffi/release/web_abi.mjs` and dropping `@babel/parser` from `flake.nix` and `mise.windows.toml`), exposing the Rust packaging interface that `ffi-split` target crates implement directly.

Non-goals: porting individual language packagers before `ffi-split` creates their crates (each `ffi-split` quest ports its own targets over this core), rewriting PEP 517 `ffi/release/backend.py` out of Python (pip requires Python inside sdists), or deleting `ffi/release/package.py` before the final `ffi-split` quest finishes migrating all 8 targets.

## Plan

Decided 2026-12-11 (maintainer, `/quest-plan` in `rust2`):
- ✅ Port `ffi/release/package.py`, `ffi/release/std.py`, and `ffi/release/web_abi.mjs` into Rust (`ffi/pack/` + per-target crates), keeping only the small PEP 517 `backend.py` shim in Python (rejected: keeping a Python packager split per target; only replacing `web_abi.mjs`).
- ✅ Land the `ffi/pack/` core ahead of [ffi-split](/quest/m1/ffi-split/README.md) so `ffi-split` implements each target's packager directly in Rust inside `ffi/<target>/` without splitting `package.py` into intermediate Python modules.

Implementation:
- **Replace `ffi/release/web_abi.mjs` with `oxc`:**
  - Implement the `.d.ts` backward-compatibility check generator in `ffi/pack/` using `oxc` (already in the workspace for `rust2-ffi`), matching `ffi/release/web_abi.mjs`'s exact checks and verifying parity on existing `test_package.py` / `api_web_package` cases.
  - Delete `ffi/release/web_abi.mjs` and remove `babel-parser` / `BABEL_PARSER` from `flake.nix`, `mise.windows.toml`, `mise.windows.lock`, and `sh/check-mise.py`.
- **Port `ffi/release/std.py` and shared `package.py` core into `ffi/pack/`:**
  - Port `std.py`'s `abi.txt` freeze verification and multi-target `cargo-semver-checks` runner (including an exit-0 JSON mode compatible with `rust2-release`'s `[workspace.metadata.release].check` hook for [release-multi-workspace](/quest/m2/release-multi-workspace.md)), deleting `ffi/release/std.py` and `ffi/release/test_std.py` once Rust unit/integration tests cover every verdict case.
  - Implement the shared binding-release primitives over `rust2-ir`, `serde_json`, `semver`, `tar`/`flate2`/`zip`, and `sha2`: `facts` / tag / release-branch pin validation, GitHub release `api.json` baseline discovery and `changes.md` generation, deterministic archive writing, `llvm-objcopy` symbol hiding and dual-archive link verification, package size tables/limits, and `std.json` + `origin/release` freeze checking.
  - Define the per-target packager trait and CLI subcommands (`rust2-pack <target> ...`, `rust2-pack std ...`, `rust2-pack init ...`) so `ffi-split` plugs C/C++, Swift, Go, Python, Kotlin, Web, and Node packaging straight into `ffi/pack/` and shrinks `.github/workflows/bindings.yml` to a thin matrix caller as each target migrates.
- Verify all `test_std` and `web_abi` regression cases fail on deliberate ABI breaks and pass under `just ci`.

## Required

- [Trim low-ROI extras from ffi/release packaging and bindings.yml](/quest/m0/trim-ffi-release-extras.md) - avoids porting dropped `cp315-abi3t`, CPS, and extra sdist jobs
- [Flip root workspace to stable, isolate nightly/, and extract step/](/quest/m1/repo-restructure/workspace-flip.md) - places `ffi/pack/` directly in the root stable workspace

## Related

- [Extract stable rust2-c and split C-ABI backends](/quest/m1/ffi-split/c-and-c-bindings.md) - first `ffi-split` consumer implementing C/C++, Swift, and Go packagers over `ffi/pack`
- [Extend rust2-release for multi-workspace repos and migrate rust2's crates](/quest/m2/release-multi-workspace.md) - consumes `rust2-pack std`'s check hook
