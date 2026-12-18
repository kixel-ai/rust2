# [M] Provision the nightly toolchain before native C++ fixtures start

## Goal

Both Apple Clang and MSVC run `just ffi test cpp` from a cold rustup home through actual exports. The complete pinned nightly is ready once before any parallel fixture needs it.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Provision in the shared launcher so local cold runs get the same ordering as the scheduled jobs. A workflow-only install leaves local runs exposed to concurrent setup.

Reproduce the [Apple Clang](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212713) and [MSVC](https://github.com/kixel-ai/rust2/actions/runs/49857539697/job/153633212917) failures with isolated rustup homes and trace the first users. Distinguish overlapping installers from failed downloads on each host. [The stable CLI split](https://github.com/kixel-ai/rust2/pull/1883) moved FFI tests to stable. The FFI arm of `Project::test` in `xtask/src/project.rs` changes directory without preparing nightly.

Before launching stable nextest, reuse `Repo::nightly` in `xtask/src/toolchain.rs`. Keep the dev-shell path intact. On rustup, probe from `nightly/` with inherited overrides cleared so the manifest supplies all components and targets. A channel override alone misses those requirements. In `ffi/tests/fixtures/shapes.rs`, put the shapes census’s `cargo metadata` step inside the exporter lock so a cold metadata lookup cannot race `Tests::ffi` during setup.

On both operating systems verify the pinned Cargo, compiler, components and targets before the first consumer. Verify the pinned `rust2-extract` build before export. Run the parallel C++ cases through extraction, compilation and execution with the native compiler, then repeat warm without another install. Exercise a failed setup and confirm no fixture starts.

## Hosts

- macos - Apple Clang with rustup
- windows - MSVC with rustup

## Closes

- [#1982](https://github.com/kixel-ai/rust2/issues/1982)
