# [S] Add kixel-ai/quest setup-mbx (OIDC) to GitHub-hosted Rust workflows

## Goal

Add `kixel-ai/quest/.github/actions/setup-mbx` (`auth: oidc`, pinned to a Quest commit) to `rust2`'s eligible credential-free GitHub-hosted Rust workflows (`nightly.yml`'s non-corpus/non-coverage/non-bench standalone jobs, `valgrind.yml`, and `canary.yml`) so hosted runs warm from the shared public `mbx` bucket, keeping secret-bearing release/Unity jobs, untrusted third-party build scripts, the reusable read-only `bindings.yml` builder, self-hosted `queue-build.yml`, nightly `coverage`, and nightly `ffi-bench`'s local benchmark store unchanged.

## Plan

Decided 2026-12-07 (maintainer, `/quest-import` on [#1516](https://github.com/kixel-ai/rust2/issues/1516)):

- ✅ Re-scope [#1516](https://github.com/kixel-ai/rust2/issues/1516) from replacing existing inline `jdx/mr-boxington-action` setups (neither existing site can use `setup-mbx`: `queue-build.yml` runs on `[self-hosted, public]`, which `setup-mbx` rejects, and `nightly.yml`'s `ffi-bench` deliberately uses `backend: local` into a per-round scratch store) to adding `setup-mbx` (`auth: oidc`) across all eligible GitHub-hosted Rust workflows (promoted to `m0` on 2026-12-10 as zero-research CI velocity paid on every run; rejected: closing as not applicable; rolling out to `nightly.yml` only; dropping).

Implementation (upstream [kixel-ai/quest#1578](https://github.com/kixel-ai/quest/pull/1578) is merged):

- Pin `kixel-ai/quest/.github/actions/setup-mbx@<sha>` with `auth: oidc` and grant `id-token: write` only on the eligible jobs in `nightly.yml` (the standalone hosted Rust jobs: `gate`, `driver-windows`, `ts`, `bench`, `ffi-api`, `ffi`, `ffi-shapes`, `ffi-web`, `ffi-sanitize`, `ffi-cpp`, `ffi-android`, `ffi-react-native-host`, `ffi-react-native-android`, `ffi-react-native-ios`, and `census`), `valgrind.yml`, and `canary.yml`.
- Explicitly exclude and leave untouched:
  - `.github/workflows/queue-build.yml` (self-hosted `public` runner with persistent local store; `setup-mbx` rejects self-hosted runners).
  - `nightly.yml`'s `ffi-corpus` job (`nightly.yml:320`, executes third-party crate build scripts on a runner that must hold no secrets or shared-cache write credentials).
  - `nightly.yml`'s `coverage` job (deliberately builds cold without `mbx` so `strace` observes compiled sources) and `ffi-bench` job (deliberately benchmarks isolated local `MBX_CACHE_DIR` stores).
  - `.github/workflows/bindings.yml` and `.github/workflows/bindings-test.yml` (`bindings.yml` is a reusable read-only builder holding no credentials, called with `contents: read` by `nightly.yml`, `bindings-test.yml`, and downstream consumer release workflows from `ffi/release/release.yml`, so requesting `id-token: write` inside it would break callers and its read-only contract).
  - `.github/workflows/std.yml`, `.github/workflows/kla.yml`, and `.github/workflows/unity.yml` (secret-bearing `release` / `unity` environment jobs; release publishes and Unity credentials must not execute artifacts pulled from a cross-repo shared cache).
- Note that `flake.nix` already restores `mbx`'s Cargo shim ahead of the Nix dev-shell toolchain; verify the migrated jobs pass `Check the mbx cache` and hit the remote cache on a second run, reporting any upstream `setup-mbx` problems on `kixel-ai/quest`.

## Closes

- [#1516](https://github.com/kixel-ai/rust2/issues/1516)
