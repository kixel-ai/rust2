# [S] Extend rust2-release for multi-workspace repos and migrate rust2's crates

## Goal

`rust2-release` supports `--manifest-path` (and multi-workspace repo configs) across `plan`, `bump`, `publish`, and `run`, and `kixel-ai/rust2` switches its publishable crates (`kla`, `rust2-std`, `rust2-release`, and the unified nightly workspace) onto `rust2-release`, retiring `.github/workflows/kla.yml` and `std.yml`'s crate job. `std.yml` keeps publishing each language's std package, which `rust2-release` leaves to its own publisher ([release-branch](/quest/m1/release-branch/README.md)).

Non-goals: adding `rustc_private` to `rust2-release` (it stays pure stable Rust), or publishing `rust2-ts`/`rust2-driver` `0.1.0` yet (owned by [publish](/quest/m2/ts-release/publish.md)).

## Plan

Implements the `rust2-release` alignment for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03), sequenced after [m1/release](/quest/m1/release/README.md) so `moq` and `rind` cutover is not delayed:

- **Multi-workspace support in `rust2-release`:**
  - Accept `--manifest-path <Cargo.toml>` (repeatable or single) on `plan`, `bump`, `publish`, and `run`, plus an optional `[workspace.metadata.release]` / root config discovery path when a repository holds multiple Cargo workspaces with different toolchains (`rust2`'s standalone stable workspaces `kla/`, extracted `ffi/runtime/std/`, and `release/`, plus the unified nightly workspace once bootstrapped).
  - Keep `rust2-release` 100% pure stable Rust: each workspace runs `cargo metadata` / `cargo package` / `cargo doc` with that workspace's own `rust-toolchain.toml` (honoring `rustup` per workspace directory) while `rust2-release` itself builds and runs on stable.
  - **Handle `rustc_private` crates across nightly bumps:** under [the planner's API checks](/release/README.md), every changed library runs a baseline `rustdoc` build of `=<published>` on the current toolchain. After a 6-week nightly bump (`feat!:`), compiling the previously published `rust2-driver` on the new nightly fails whenever rustc internal APIs changed, aborting `plan` before the `!:` breaking floor can cut `0.(N+1).0`. Skip baseline `rustdoc` / `cargo-semver-checks` for a crate when a breaking `!:` floor or changed nightly toolchain pin already requires a breaking release, while retaining ordinary Rust API checks for same-nightly patches.
  - **Keep the nightly workspace out of live automated cutover until bootstrap:** `rust2-release plan` rejects `[workspace.metadata.release.groups]` members whose manifests still have `publish = false` ([planner](/release/README.md#configuration)). Migrate `kla` and `rust2-std` (and `rust2-release` if publishable) onto `rust2-release` here, and keep the unified nightly workspace and its `rust2-driver`/`rust2-ts` shared-minor version group out of `rust2`'s live release config until [publish](/quest/m2/ts-release/publish.md) flips `publish = true` and bootstraps `0.1.0` (exercising the shared-minor group and nightly-bump behavior in fixture tests here).
  - Ensure `rust2-std`'s ABI invariant check (`ffi/release/std.py` verifying `abi.txt` has not changed within an ABI minor line, and its `api()` running `cargo-semver-checks` on Linux and Windows with no features, `dart`, `node`, and `dart,node`, and on wasm32-wasip1 with `web`, which rust2-release's one-host, all-features check would not cover) plugs cleanly into `[workspace.metadata.release].check` (exit-0 JSON adapter) so moving `rust2-std` off `std.yml`'s crate job keeps every safety check intact.
- **Move the trusted publisher before retiring the old jobs:** the `release` environment already admits only the `release` branch ([publish](/quest/m1/release-branch/publish.md)), where `rust2-release run` runs. Register the `rust2-release` workflow and that environment as the trusted publisher for `kla` and `rust2-std`, give the release App a bypass for its direct push to `release` (a `repo-settings` change, as Kixel Quest's shared contract plans), push the `<crate>-v<version>` tag `rust2-release` needs for each crate's latest published version at the commit it was published from (`kla.yml` and `std.yml` push none), and verify a run publishes from `release`, **before** deleting `kla.yml` and `std.yml`'s crate job.

Tests: fixture tests covering (1) two separate workspaces in one git repository (including an artifact crate in a shared-minor group with a workspace lib crate) exercising `plan`, `bump`, `publish`, and `run --dry-run`, (2) a `rustc_private` / nightly-bump breaking transition skipping baseline `rustdoc` and producing `0.(N+1).0` cleanly without aborting while same-nightly patches still run API checks, and (3) `rust2-release plan --dry-run` against `kixel-ai/rust2` itself.

## Required

- [rust2-release: fast workspace releaser replacing release-plz](/quest/m1/release/README.md) - provides the core `plan`, `semver`, `bump`, `publish`, and `run` implementation
- [Cut releases from a release branch](/quest/m1/release-branch/README.md) - the branch and environment `rust2-release run` publishes from
- [Publish every bump directly](/quest/m1/release-direct-publish.md) - the ungated `run` this migration adopts
