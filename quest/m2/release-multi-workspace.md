# [S] Extend rust2-release for multi-workspace repos and migrate rust2's crates

## Goal

`rust2-release` supports `--manifest-path` (and multi-workspace repo configs) across `plan`, `bump`, `publish`, and `run`, and `kixel-ai/rust2` switches its publishable crates (`rust2-std`, `rust2-release`, and the unified nightly workspace) onto `rust2-release`, retiring `std.yml`'s crate job (`kla` moved to `kixel-ai/kla`). `std.yml` keeps publishing each language's std package, which `rust2-release` leaves to its own publisher ([Releases](/CONTRIBUTING.md#releases)).

Non-goals: adding `rustc_private` to `rust2-release` (it stays pure stable Rust), or publishing `rust2-ts`/`rust2-driver` `0.1.0` yet (owned by [publish](/quest/m2/ts-release/publish.md)).

## Plan

Decided 2026-12-10 (maintainer, `/quest-plan` backlog audit): ✅ extracted out of `m2/ts-release/` so `m1/ts-simplify` does not block `rust2-release` multi-workspace support and workflow wiring. Land the multi-workspace `rust2-release` changes, workflow wiring, `just cut` / freeze-check updates, and fixture / `--dry-run` tests now without cutting `release`; keep `std.yml`'s crate job intact until [verify-first-release-cut](/quest/m3/verify-first-release-cut.md)'s ABI 2 freeze lifts (live cut verification and retiring `std.yml`'s crate job happen once the freeze lifts; `kla` moved to `kixel-ai/kla`; rejected: lifting the freeze early).

- **Multi-workspace support in `rust2-release`:**
  - Accept `--manifest-path <Cargo.toml>` (repeatable or single) on `plan`, `bump`, `publish`, and `run`, plus an optional `[workspace.metadata.release]` / root config discovery path when a repository holds multiple Cargo workspaces with different toolchains (`rust2` has two workspaces: the root stable workspace holding `ffi/std/` and `release/`, plus `nightly/` once bootstrapped).
  - Keep `rust2-release` 100% pure stable Rust: each workspace runs `cargo metadata` / `cargo package` / `cargo doc` with that workspace's own `rust-toolchain.toml` (honoring `rustup` per workspace directory) while `rust2-release` itself builds and runs on stable.
  - **Handle `rustc_private` crates across nightly bumps:** under [the planner's API checks](/release/README.md), every changed library runs a baseline `rustdoc` build of `=<published>` on the current toolchain. After a 6-week nightly bump (`feat!:`), compiling the previously published `rust2-driver` on the new nightly fails whenever rustc internal APIs changed, aborting `plan` before the `!:` breaking floor can cut `0.(N+1).0`. Skip baseline `rustdoc` / `cargo-semver-checks` for a crate when a breaking `!:` floor or changed nightly toolchain pin already requires a breaking release, while retaining ordinary Rust API checks for same-nightly patches.
  - **Keep the nightly workspace out of live automated cutover until bootstrap:** `rust2-release plan` rejects `[workspace.metadata.release.groups]` members whose manifests still have `publish = false` ([planner](/release/README.md#configuration)). Migrate `rust2-std` (and `rust2-release` if publishable) onto `rust2-release` here, and keep the unified nightly workspace and its `rust2-driver`/`rust2-ts` shared-minor version group out of `rust2`'s live release config until [publish](/quest/m2/ts-release/publish.md) flips `publish = true` and bootstraps `0.1.0` (exercising the shared-minor group and nightly-bump behavior in fixture tests here).
  - Wire `rust2-std`'s ABI invariant check (`abi.txt` freeze + multi-target `cargo-semver-checks`, whose exit-0 JSON check mode is built by [rust2-pack-core](/quest/m1/repo-restructure/rust2-pack-core.md)) into `[workspace.metadata.release].check` so moving `rust2-std` off `std.yml`'s crate job keeps every safety check intact without duplicating the adapter.
- **Prepare `rust2-release` workflow, baseline tags, and freeze checks without colliding with live `std.yml`:** the `release` environment already admits only the `release` branch. Push the `<crate>-v<version>` baseline tag that `rust2-release` requires for each already-published crate (`rust2-std`) at the exact commit it was published from (`std.yml` pushes none; without those tags `rust2-release plan` fails on takeover). Add the `rust2-release` workflow (kept manual-only / not triggered on `push: branches: [release]` while `std.yml`'s crate job remains active so the first cut cannot double-publish), `rust2-release verify` in the `release` merge queue, `just cut` (`xtask cut` after [xtask](/quest/m1/repo-restructure/xtask.md)), `CONTRIBUTING.md`'s `## Releases` version-ownership rules, and the freeze checks (`xtask frozen`, `rust2-pack` std freeze/API checks) on `main`, verified with `rust2-release plan` and `rust2-release run --dry-run`. Enabling `rust2-release run` on `release`, verifying the initial publish and second promotion after a bot bump, and deleting `std.yml`'s crate job are owned by [verify-first-release-cut](/quest/m3/verify-first-release-cut.md) once the ABI 2 freeze lifts.

Tests: fixture tests covering (1) two separate workspaces in one git repository (including an artifact crate in a shared-minor group with a workspace lib crate) exercising `plan`, `bump`, `publish`, `verify`, and `run --dry-run`, (2) a `rustc_private` / nightly-bump breaking transition skipping baseline `rustdoc` and producing `0.(N+1).0` cleanly without aborting while same-nightly patches still run API checks, and (3) `rust2-release plan` and `rust2-release run --dry-run` against `kixel-ai/rust2` itself.

## Required

- [Build stable rust2-pack library core and replace web_abi.mjs with oxc](/quest/m1/repo-restructure/rust2-pack-core.md) - provides the exit-0 JSON `rust2-std` ABI check hook wired into `[workspace.metadata.release].check`
- [Replace sub-justfiles and non-dispatch sh/* scripts with stable Rust xtask](/quest/m1/repo-restructure/xtask.md) - provides `xtask cut` and `xtask frozen` referenced by the release workflow and freeze checks

## Related

- [Verify the first release cut](/quest/m3/verify-first-release-cut.md) - owns enabling `rust2-release run`, verifying initial + second promotion, and deleting `std.yml`'s crate job once the ABI 2 freeze lifts

