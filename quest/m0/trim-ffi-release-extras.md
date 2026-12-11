# [M] Trim low-ROI extras from ffi/release packaging and bindings.yml

## Goal

Remove `cp315-abi3t` free-threaded Python wheels, CPS (`lib/cps/*.cps`) C/C++ package metadata, and the three cross-OS Python `python-sdist` CI consumer rebuild jobs (Alpine musl, Intel macOS, Windows arm64) from `ffi/release/` and `.github/workflows/bindings.yml`, while keeping `cp311-abi3` wheels, the published Python sdist (verified by local `ffi/release/test_package.py` checks), CMake/pkg-config archives, and all 8 kept targets' primary release checks.

Non-goals: removing `moq-packages`'s per-crate split or `default`/`all` native variants, removing `cp311-abi3` wheels, stopping publication of the Python sdist, or removing CMake and pkg-config support.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` portfolio audit):
- ✅ Keep `moq-packages` (per-crate split plus `default`/`all` native variants, which saves 13+ MiB native and ~1.3 MiB brotli WASM for net-only `moq` callers) while cutting `std-two-exports`, `std-foreign-vec`, and low-ROI release-builder extras (`cp315-abi3t`, CPS, and the 3 extra sdist OS rebuild jobs) to trim `bindings.yml` build time and maintenance (rejected: keeping all release-builder extras; cutting `moq-packages` dual variants).

Implementation:
- **Python wheels (`ffi/release/package.py`, `ffi/release/backend.py`, `.github/workflows/bindings.yml`):**
  - Drop `cp315-abi3t` free-threaded wheel building, tagging, and verification, shipping `cp311-abi3` wheels alone.
  - Keep building and publishing the Python sdist (covered by `ffi/release/test_package.py` archive and rebuild tests), and remove only the three cross-OS `python-sdist` CI consumer rebuild jobs (Alpine musl, Intel macOS, Windows arm64) from `.github/workflows/bindings.yml`.
- **C and C++ archives (`ffi/release/package.py`, `.github/workflows/bindings.yml`):**
  - Drop `lib/cps/<lib>.cps` generation and CPS consumer verification, keeping CMake (`lib/cmake/<lib>/<lib>-config.cmake`) and `pkg-config` (`lib/pkgconfig/<lib>.pc`).
- Update `ffi/release/README.md` and `ffi/tests/` for the trimmed matrix and verify `just ci` passes.

## Required

- [Delete C#/Unity, Dart/Flutter, and React Native targets from rust2-ffi](/quest/m0/delete-unused-ffi-targets.md) - avoids merge conflicts in `ffi/release/package.py` and `.github/workflows/bindings.yml`
