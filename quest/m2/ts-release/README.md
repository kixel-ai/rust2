# Prebuilt rust2-ts releases and shared driver packaging

## Goal

Someone without Nix can install a pinned `rust2-ts` version from a prebuilt `crabx` release on Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), or Windows (`x86_64`) and translate a Rust crate with zero config file, over a shared `rust2-driver` launcher, user-cached MIR sysroot, and `rust2-release` multi-workspace publishing.

Non-goals: changing the WASM browser route for `moq`, publishing the `rs.ts` runtime to npm (waits until two generated packages need it), adding `rustc_private` to `rust2-release`, adding a `.d.ts` corpus output-semver checker before the WASM gate, or publishing `rust2-ffi` in this epic.

## Plan

Decided with the maintainer on 2026-12-03 (earlier session and `/quest-plan` in `rust2`):

- ✅ **Ship prebuilt `rust2-ts` regardless of the WASM gate:** overrides m2's "until the gate reports, translator work is only what the gate needs" ([m2](/quest/m2/README.md), [wasm](/quest/m2/wasm/README.md)) for this release and ergonomic packaging work only. WASM stays `moq`'s browser route, and `rust2-ts` stays a `0.x` experiment with no promise of stable output (rejected: waiting for the gate; docs-only `nix run`; dropping it; publishing npm `rs.ts` now).
- ✅ **Scope (shared driver foundation + prebuilt `rust2-ts` + ergonomic CLI + `rust2-release` alignment):** solve `rustc_private` packaging, MIR sysroot caching, and CLI parsing once in `rust2-driver` so `rust2-ffi`, `rust2-pub`, and `rust2-lean` inherit the same foundation later, make `ts.toml` and `tsc` optional when `[bind]` is empty, and align `rust2-release` so `rust2` can release its own crates without bespoke workflows (rejected: broad scope also publishing `rust2-ffi` and a `--help` CLI-semver checker now; narrow `rust2-ts`-only hack; drop).
- ✅ **Bundle and missing-toolchain UX (driver + `rustup` + opt-in `setup`):** ship driver binaries only; the pinned nightly comes from `rustup`. On a plain run, a missing toolchain, component, or target fails loudly with the exact `rustup toolchain install ...` command (never downloading silently); an explicit `setup` subcommand installs the exact nightly, components, and target and warms the cached sysroot in one step (rejected: self-contained archive with `librustc_driver`, std, and cargo; `nix bundle`; fail-only with no `setup` subcommand).
- ✅ **Channel and platforms (crates.io + `crabx` across 4 platforms):** publish both `rust2-ts` and `rust2-driver` permanently to crates.io (`rust2-std` is already published via [#1145](https://github.com/kixel-ai/rust2/pull/1145); the 2026-11-02 rejection in [m1](/quest/m1/README.md) was only for the retired UniFFI fork), with prebuilt archives from `crabx` for `x86_64` and `aarch64` Linux (glibc), `arm64` macOS, and `x86_64` Windows (rejected: publishing `rust2-ts` only and inlining `driver/`; GitHub Releases install script; npm platform packages; Linux/macOS only; Linux only).
- ✅ **Versioning rule (`0.MINOR.PATCH` under `rust2-release`):** put `rust2-driver` and `rust2-ts` in a shared-minor version group (`[workspace.metadata.release.groups]`) so every 6-week nightly bump ([nightly-bump](/quest/m0/nightly-bump.md)) and any breaking change in shared `rust2-driver` CLI parsing or `rust2-ts` cuts `0.(MINOR+1).0` for both crates via conventional `!:`, while fixes on the same nightly auto-publish as `0.MINOR.(PATCH+1)`. Defer `.d.ts` corpus output-semver diffing until `rust2-ts` passes the WASM gate, and keep `rustc_private` out of `rust2-release` (rejected: adding a `.d.ts` corpus checker now; CalVer `0.<YYYYMMDD>.<patch>` tied to the nightly date).
- ✅ **MIR sysroot outside Nix (shared OS user cache from `rust-src`):** auto-build once per `(nightly, target, profile)` into the OS user cache directory via offline `cargo check -Zbuild-std=core,alloc,std,panic_abort`, overridable with `RUST2_SYSROOT` for Nix, verifying cold wall time empirically (rejected: hosting and downloading prebuilt sysroot tarballs from GitHub Releases; keeping per-target-directory `-Zbuild-std` rebuilds).
- ✅ **Release plumbing and workspace layout:** wait on [rust2-release](/quest/m1/release/README.md), publish `rust2-driver` and `rust2-ts` from the existing unified nightly workspace at the repository root (landed in [PR #1300](https://github.com/kixel-ai/rust2/pull/1300); `go/` is scheduled for deletion in [delete-go-translator](/quest/m0/delete-go-translator.md) and stable FFI backends move out in [ffi-split](/quest/m1/ffi-split/README.md)), extend `rust2-release` with `--manifest-path` / multi-workspace support so `rust2` can dogfood it across stable and nightly workspaces, and use `crabx` as is, with `binaries.yml` landed before `0.1.0` so it builds, attests, and publishes archives after each publish ([kixel-ai/crabx#140](https://github.com/kixel-ai/crabx/issues/140)'s pre-publish candidate archives were closed as won't fix on 2026-12-05) (rejected: pre-publish candidate archives; keeping separate nightly workspaces; adding a temporary `kla.yml`-style publish workflow for `rust2-ts`).

Decided with the maintainer on 2026-12-04 (`/quest-plan` in `rust2`): ✅ pause this epic behind [simplify rust2-ts](/quest/m1/ts-simplify/README.md) so prebuilt `rust2-ts` binaries ship the slimmed safe-Rust DOM/Web-API translator over `@rust2/std` rather than locking in the 90k-LOC design (rejected: keeping `ts-release` shipping in parallel during simplification).

## Required

- [Simplify rust2-ts into a pure safe-Rust DOM and Web-API translator](/quest/m1/ts-simplify/README.md) - settles the simplified `rust2-ts` runtime and CLI before cutting prebuilt releases

## Related

- [rust2-release](/quest/m1/release/README.md) - workspace releaser extended for `rust2`'s multi-workspace layout
- [Bump the rustc nightly, on a schedule](/quest/m0/nightly-bump.md) - cuts breaking `0.(MINOR+1).0` releases once `rust2-ts` and `rust2-driver` publish
- [rust2-ts with no ts.toml](/quest/m3/ts-configless.md) - retires `[bind]` and `--cfg rust2_ts` behind the WASM gate
- [type-check in process with tsrs](/quest/m3/ts-tsrs.md) - removes the remaining external `tsc` dependency for `[bind]` users once `tsrs` stabilizes
