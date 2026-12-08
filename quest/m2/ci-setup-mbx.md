# [S] Add kixel-ai/quest setup-mbx (OIDC) to GitHub-hosted Rust workflows

## Goal

Add `kixel-ai/quest/.github/actions/setup-mbx` (`auth: oidc`, pinned to a Quest commit) to `rust2`'s eligible GitHub-hosted Rust workflows (`nightly.yml`, `bindings.yml`, `bindings-test.yml`, `valgrind.yml`, `canary.yml`, and `std.yml`) so hosted runs warm from the shared public `mbx` bucket, leaving self-hosted `queue-build.yml`, nightly `coverage`, and nightly `ffi-bench`'s local benchmark store unchanged.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1516](https://github.com/kixel-ai/rust2/issues/1516)):

- ✅ Re-scope [#1516](https://github.com/kixel-ai/rust2/issues/1516) from replacing existing inline `jdx/mr-boxington-action` setups (neither existing site can use `setup-mbx`: `queue-build.yml` runs on `[self-hosted, public]`, which `setup-mbx` rejects, and `nightly.yml`'s `ffi-bench` deliberately uses `backend: local` into a per-round scratch store) to adding `setup-mbx` (`auth: oidc`) across all eligible GitHub-hosted Rust workflows in m2 (rejected: closing as not applicable; rolling out to `nightly.yml` only; dropping).

Implementation (upstream [kixel-ai/quest#1578](https://github.com/kixel-ai/quest/pull/1578) is merged):

- Pin `kixel-ai/quest/.github/actions/setup-mbx@<sha>` with `auth: oidc` and grant `id-token: write` only on the jobs that call it across `nightly.yml`, `bindings.yml`, `bindings-test.yml`, `valgrind.yml`, `canary.yml`, and `std.yml`.
- Keep `.github/workflows/queue-build.yml` (self-hosted local store), `nightly.yml`'s `coverage` job (deliberately builds cold without `mbx` so `strace` observes compiled sources), and `nightly.yml`'s `ffi-bench` job (deliberately benchmarks isolated local `MBX_CACHE_DIR` stores) untouched.
- Note that `flake.nix` already restores `mbx`'s Cargo shim ahead of the Nix dev-shell toolchain; verify the migrated jobs pass `Check the mbx cache` and hit the remote cache on a second run, reporting any upstream `setup-mbx` problems on `kixel-ai/quest`.

## Closes

- [#1516](https://github.com/kixel-ai/rust2/issues/1516)
