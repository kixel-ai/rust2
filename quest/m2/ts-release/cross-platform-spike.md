# [M] Cross-platform rust2-ts verification, Windows launcher, and crabx dry-run spike

## Goal

`rust2-ts` and `rust2-driver` pass `cargo package --locked`, rule out unsupported `crabx` targets cleanly with `compile_error!`, pass `crabx-dry-run.yml` on Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), and Windows (`x86_64`), and run a real non-Nix smoke translation on each of those four platforms.

Non-goals: publishing to crates.io or pushing release tags (owned by [publish](/quest/m2/ts-release/publish.md)).

## Plan

Resolves the cross-platform and `crabx` pipeline unknowns for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Verify the Windows launcher** (the path separator fixes in `ts/src/check.rs` and `ts/src/browser.rs` moved to [m0's ts quest](/quest/m0/windows-checks/ts.md) on 2026-12-05, which makes rust2-ts's tests pass on Windows):
  - Verify `ts/src/cli.rs`, `ts/src/driver.rs`, and the `rust2-driver` launcher handle Windows `.exe` sibling lookup, `PATH` DLL loading for `librustc_driver.dll`, and path canonicalization (`\\?\` prefix handling).
- **Rule out genuinely unsupported targets without breaking native builds:**
  - `crabx` builds all 8 targets (`x86_64`/`aarch64` × `linux-gnu`, `linux-musl`, `apple-darwin`, `pc-windows-msvc`). `musl` cannot link `librustc_driver` dynamically (`crabx`'s pipeline rejects any musl binary with a dynamic interpreter). Gate `rust2-driver` in `ts/Cargo.toml` under `[target.'cfg(not(target_env = "musl"))'.dependencies]` (so Cargo never tries to compile `rust2-driver` on a musl runner lacking `rustc-dev` before reaching `ts/`'s guard) and add a target-gated `compile_error!` inside `ts/` (never in shared `rust2-driver`, so other tools are unaffected) for `target_env = "musl"`, gating out all `rustc_private`-dependent code on musl so `crabx`'s `rules_out` classifier recognizes the skip cleanly without secondary errors.
  - Do NOT add a source-level `compile_error!` for `x86_64-apple-darwin` (which `flake.nix` builds natively) or other buildable targets merely omitted from the prebuilt archive matrix. Instead, verify in `crabx-dry-run.yml` whether `x86_64-apple-darwin` and `aarch64-pc-windows-msvc` cross-build cleanly or require target selection in `crabx`'s pipeline; if `crabx` needs pipeline-level target selection so omitted targets do not break native source builds, file a concrete issue in `kixel-ai/crabx` and add it to [publish](/quest/m2/ts-release/publish.md)'s `## Waiting`.
- **Stage publishable manifests and verify `crabx` build compatibility empirically:**
  - `crabx-dry-run.yml` skips any crate with `publish = false`, so running a dry run before staging publishable manifests can pass on an unrelated binary without ever building `rust2-ts`. On the spike/candidate commit (withholding actual crates.io upload), set `publish = true` and `version = "0.1.0"` on `rust2-driver` and `rust2-ts` (with `rust2-driver = { version = "0.1.0", path = "../driver" }`, and no out-of-package `build` script), and verify `cargo package --locked --list` for both crates (licenses, README, description, repository, keywords, categories, no fixture bloat).
  - Verify `crabx` build compatibility empirically across all four target platforms using two explicit checks on those staged publishable manifests: (a) run stock `crabx-dry-run.yml` to verify target discovery and musl skip classification, and (b) run a spike-owned matrix job that invokes the pinned `crabx` build script (`pipeline/pipeline.py build`) and unpacks and smoke-tests the produced `.tgz` archive in the same job (since stock `crabx-dry-run.yml` sets `upload: false` and has no smoke-test hook), verifying:
    1. `cargo-zigbuild` (`x86_64/aarch64-unknown-linux-gnu.2.28`) links `librustc_driver` dynamically without broken symbol versions or build-host rpaths;
    2. `cargo-auditable` succeeds on `rustc_private` binaries;
    3. `THIRD-PARTY-NOTICES.txt` generation and multi-binary `.tgz` archiving (`rust2-ts` + `rust2-ts-driver`) succeed cleanly;
    4. Unpacking the built archive into a clean directory (with only `rustup` + pinned nightly on `PATH`, no Nix) executes BOTH `rust2-ts` and `rust2-ts-driver` via `rust2-ts --version` and a real smoke translation on Linux (`x86_64` and `aarch64`), macOS (`arm64`), and Windows (`x86_64`).
  - If any `crabx` pipeline defect is found, file a concrete reproduction issue in `kixel-ai/crabx` and add it as a `## Waiting` entry on [publish](/quest/m2/ts-release/publish.md).
  - Add a non-Nix macOS and Windows smoke translation check to `.github/workflows/nightly.yml` (matching how `ffi-api` already exercises macOS/Windows without Nix).

## Hosts

- windows - verify native Windows launcher, DLL loading, path handling, and smoke translation.

## Required

- [rust2-ts on Windows](/quest/m0/windows-checks/ts.md) - rust2-ts's path handling and tests pass on Windows first
- [Config-optional rust2-ts CLI, --version, and optional tsc without [bind]](/quest/m2/ts-release/cli-ergonomics.md) - exercises the final user-facing CLI and optional `tsc` behavior across platforms

## Related

- [#1271](https://github.com/kixel-ai/rust2/issues/1271) - running driver tests on Windows in nightly CI
