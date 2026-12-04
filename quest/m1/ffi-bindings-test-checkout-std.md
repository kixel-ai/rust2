# [M] Binding package tests use the checkout's rust2-std

## Goal

Dispatching `bindings-test.yml` (Check or Nightly) on a branch that bumps `rust2-std` to a
version crates.io doesn't hold yet exports and tests against that branch's runtime. Release
exports through `bindings.yml` keep using the published `rust2-std`.

## Plan

The exporter's generated manifest depends on the published `rust2-std` (`ffi/src/glue.rs`),
and `just ffi run` leaves `RUST2_STD` unset. Every PR that changes the runtime bumps its
own `rust2-std` patch, and `std.yml` publishes only from `main`, so dispatching on such a
branch fails at the export before any consumer runs. Nightly on `main` fails the same way
between a bump's merge and its publish. Found by review of
[#1146](https://github.com/kixel-ai/rust2/pull/1146).

Decided with the maintainer on 2026-12-04, in /quest-import:

- ✅ `bindings-test.yml`'s fixture exports opt into the checkout's runtime through the
  export, the reproduction build and the web exports (rejected: skipping the export when the
  version is unpublished, which tests nothing for exactly the PRs that change std).
- Each build points `RUST2_STD` at the runtime in its own checkout (`source/`,
  `again/source/`), never a shared one: `sdist()` lays out local crates relative to their
  common ancestor, so a shared path would make identical sources produce different archives.
  The sdist already bundles and relocates local dependencies, and the Go and web consumers
  use prebuilt Rust artifacts, so no separate runtime artifact is needed.
- The exporter keeps the `RUST2_STD` patch's absolute path in the generated manifest
  (`ffi/src/glue.rs`, near "keeps its absolute path") and hashes the manifest into the
  binding's `0.0.0+<hash>` version, which packaging preserves. Write the checkout-runtime
  patch relative to the export before hashing, so builds from different checkouts get the
  same version. Local `RUST2_STD` use must still resolve. Confirm that while
  building; if a consumer does rebuild the runtime, it takes it from the sdist, never from
  the build runner's absolute path.

Verify with an unpublished bump on a branch: every consumer job passes without the
original checkout, the two builds' sdists match byte for byte, and a default release export still resolves crates.io.

## Closes

- [#1285](https://github.com/kixel-ai/rust2/issues/1285)
