# [S] Overlap each ts fixture test's native build with its translation

## Goal

A `rust2-ts` fixture test that has to rebuild runs its native wasm32 build and its translation at the same time, instead of one after the other, so an edit to a `lang` module, and a cold run, wait for the longer of the two rather than their sum.

Found in [kixel-ai/rust2#1599](https://github.com/kixel-ai/rust2/pull/1599), which grouped `nightly/ts/fixtures/lang/*` into themed crates: a one-module edit to `lang/slices` now runs its native build (~8.5 s wall, ~20 CPU-s) and then its translation (~13 s) in sequence, before `tsc` and Node. On a cold scratch every test's native build also queues on cargo's lock of the shared `wasm` target directory, which `native()` keeps shared on purpose, so each test sits idle through other tests' native builds before it starts translating, though its translation needs none of them.

## Plan

- In `nightly/ts/tests/fixtures.rs`, start a fixture's native build and its translation together (`std::thread::scope`), wherever a test runs both, resuming the native side's panic on join so its message survives.
- Keep the steps, their stamps, and `native()`'s dep-info guard as they are.
- Measure before and after, each through `nix develop --command quest gate /usr/bin/time just ts test`: once after `echo '// probe' >> nightly/ts/fixtures/lang/slices/src/arrays.rs` (then `git checkout` it), and once cold after `rm -rf target/tmp/rust2-ts`.
