# [L] Delete C#/Unity, Dart/Flutter, and React Native targets from rust2-ffi

## Goal

Remove the C#/Unity, Dart/Flutter, and React Native binding targets from `rust2-ffi`, its runtimes, tests, surface snapshots, release packager, Nix flake, and GitHub Actions workflows, leaving the 8 supported targets: C, C++, Web WASM, Node, Swift, Kotlin, Python, and Go.

Non-goals: removing Go (kept alongside the other 7 targets), removing `ffi/release/site` (`rust2.kixel.ai` Go vanity site), changing the remaining 8 targets' ABIs, or altering `cfg(rust2_ffi_proven)` leaf-proofs and multi-target `cfg` merging.

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` portfolio audit):
- ✅ Delete C#/Unity, Dart/Flutter, and React Native from `ffi/`, CI, and `m1`/`m2` quests while keeping Go plus C, C++, Web WASM, Node, Swift, Kotlin, and Python, cutting ~40% of FFI target upkeep and >50% of emulator/cross-build CI before `ffi-split` and `moq` v1 (rejected: cutting Go as well; keeping React Native; keeping all 11 targets). Any cut target can be re-introduced cleanly as its own stable crate over `rust2-ir` later if a paying consumer needs it.

Implementation:
- **Generators and runtimes (`ffi/`):**
  - Delete `ffi/src/csharp.rs`, `ffi/src/dart.rs`, `ffi/src/jsi.rs`, and remove their wiring from `ffi/src/cli.rs`, `ffi/src/export.rs`, `ffi/src/lock.rs`, `ffi/src/glue.rs`, `ffi/src/abi.rs`, `ffi/src/web.rs`, and `ffi/extract/` (including `--features dart` glue and `react-native/` emission).
  - Delete `ffi/runtime/std.cs`, `ffi/runtime/rt.dart`, `ffi/runtime/std/dart.rs`, `ffi/runtime/rust2_std/`, `ffi/runtime/rt.jsi.hpp`, `ffi/runtime/rt.rn.ts` (and any C#/Dart/RN Cargo features or runtime modules in `ffi/runtime/std/`).
- **Tests, fixtures, and surfaces:**
  - Delete `ffi/tests/unity/`, `ffi/tests/react-native-app/`, C#/Dart/RN test drivers and transcripts (`ffi/tests/api.cs`, `ffi/tests/api.dart`, `ffi/moq/moq.cs`, `ffi/moq/moq.dart`, and RN bench/test files), and remove C#/Dart/RN surface snapshots under `ffi/surface/`. Keep `ffi/moq/moq.ts` (used by `just ffi moq-node`), switching its imports directly to Node and removing the React Native import rewrite.
  - Remove C#/Dart/RN cases from `ffi/tests/fixtures.rs`, `ffi/tests/fixtures/`, and `bench/ffi/`.
- **Release packaging, Nix, and CI:**
  - Remove C#/NuGet, Dart/pub.dev/Flutter, and React Native packaging and std-package handling from `ffi/release/package.py`, `ffi/release/std.json`, `ffi/release/release.yml`, and `ffi/release/README.md`.
  - Delete `.github/workflows/unity.yml` and `.github/workflows/std-pub.yml`, and remove C#/Dart/Flutter/React Native jobs and inputs from `.github/workflows/bindings.yml`, `.github/workflows/bindings-test.yml`, `.github/workflows/nightly.yml`, and `.github/workflows/std.yml`.
  - Remove `.#ffi-csharp`, `.#ffi-dart`, and `.#ffi-react-native` devShells and unused C#/Dart/Flutter toolchains from `flake.nix` and `mise.windows.toml` (refreshing `mise.windows.lock` via `just fix-mise` if needed), and update `sh/dispatch.sh`, `README.md`, `AGENTS.md`, and `ffi/README.md`.
- Verify `just ci` passes cleanly on the 8 kept targets with zero dangling C#/Unity, Dart/Flutter, or React Native references.

## Closes

- [#1424](https://github.com/kixel-ai/rust2/issues/1424)
