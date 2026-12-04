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
  export, the reproduction build and the web exports. Jobs that rebuild from the export on
  another runner (sdist consumers, Go, web) get that runtime as an artifact staged at the
  same SHA, never through the build runner's absolute path, which `RUST2_STD`'s patch keeps
  for local use (rejected: skipping the export when the version is unpublished, which tests
  nothing for exactly the PRs that change std).

Verify with an unpublished bump on a branch: every consumer job rebuilds without the
original checkout, and a default release export still resolves crates.io.

## Closes

- [#1285](https://github.com/kixel-ai/rust2/issues/1285)
