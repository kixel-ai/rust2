# [M] Cross-platform rust2-ts verification, Windows fixes, and crabx dry-run spike

## Goal

`rust2-ts` and `rust2-driver` pass `cargo package --locked`, rule out unsupported `crabx` targets cleanly with `compile_error!`, pass `crabx-dry-run.yml` on Linux (`x86_64` and `aarch64` glibc), macOS (`arm64`), and Windows (`x86_64`), and run a real non-Nix smoke translation on each of those four platforms.

Non-goals: publishing to crates.io or pushing release tags (owned by [publish](/quest/m2/ts-release/publish.md)).

## Plan

Resolves the cross-platform and `crabx` pipeline unknowns for [prebuilt rust2-ts releases](/quest/m2/ts-release/README.md) (decided 2026-12-03):

- **Fix Windows path handling in `rust2-ts`:**
  - Normalize path separators in `ts/src/check.rs` (`real_dir`, `../<file>` in generated `tsconfig.json`, and matching `tsc`'s forward-slash diagnostics against `written` keys on Windows) and `ts/src/browser.rs` (`--remap-path-prefix`).
  - Verify `ts/src/cli.rs`, `ts/src/driver.rs`, and the `rust2-driver` launcher handle Windows `.exe` sibling lookup, `PATH` DLL loading for `librustc_driver.dll`, and path canonicalization (`\\?\` prefix handling).
- **Rule out unsupported `crabx` targets via `compile_error!`:**
  - `crabx` builds all 8 targets (`x86_64`/`aarch64` × `linux-gnu`, `linux-musl`, `apple-darwin`, `pc-windows-msvc`). `musl` cannot link `librustc_driver` dynamically (`crabx`'s pipeline rejects any musl binary with a dynamic interpreter), and cross-compiling `rustc_private` fails where `rustc-dev` for that target is unavailable.
  - Add clean target-gated `compile_error!` guards (gating out everything dependent on `rustc_private` on ruled-out targets so `crabx`'s `rules_out` classifier recognizes the skip cleanly without secondary compiler errors) for `target_env = "musl"` and any non-shipped targets (`x86_64-apple-darwin`, `aarch64-pc-windows-msvc` if unsupported).
- **Verify `crabx` build compatibility empirically:**
  - Exercise `crabx-dry-run.yml` (and local/CI checks across Linux, macOS, Windows) to verify:
    1. `cargo-zigbuild` (`x86_64/aarch64-unknown-linux-gnu.2.28`) links `librustc_driver` dynamically without broken symbol versions or build-host rpaths;
    2. `cargo-auditable` succeeds on `rustc_private` binaries;
    3. `THIRD-PARTY-NOTICES.txt` generation and multi-binary `.tgz` archiving (`rust2-ts` + `rust2-ts-driver`) succeed cleanly;
    4. Unpacking the produced archive on a clean non-Nix runner (with only `rustup` + pinned nightly installed) runs `rust2-ts --version` and translates a real fixture crate on Linux, macOS, and Windows.
  - If any `crabx` pipeline defect is found, file a concrete reproduction issue in `kixel-ai/crabx` and add it as a `## Waiting` entry on [publish](/quest/m2/ts-release/publish.md).
- **Prepare crates.io package metadata:**
  - Verify `cargo package --locked --list` for both `rust2-driver` and `rust2-ts` (licenses, README, description, repository, keywords, categories, no fixture bloat). Keep `version = "0.1.0"` ready (or `publish = true` gated on [publish](/quest/m2/ts-release/publish.md)).
  - Add a non-Nix macOS and Windows smoke translation check to `.github/workflows/nightly.yml` (matching how `ffi-api` already exercises macOS/Windows without Nix).

## Hosts

- windows - verify native Windows launcher, DLL loading, path handling, and smoke translation.

## Required

- [Config-optional rust2-ts CLI, --version, and optional tsc without [bind]](/quest/m2/ts-release/cli-ergonomics.md) - exercises the final user-facing CLI and optional `tsc` behavior across platforms

## Related

- [#1271](https://github.com/kixel-ai/rust2/issues/1271) - running driver tests on Windows in nightly CI
