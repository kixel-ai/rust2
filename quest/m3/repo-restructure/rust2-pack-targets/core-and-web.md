# [L] Port std releases, shared packaging checks and Web to rust2-pack

## Goal

Run the six language std jobs, the release freeze and the Web binding build and consumer through Rust, with the Web packager retaining staged copies of the exporter (`rust2-ffi`) and extractor (`rust2-extract`) through its last callback. Keep the native binding builds and publishers usable throughout the migration.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Put the six packagers in `ffi/pack/`. Rejected eight `ffi/<target>/` crates behind `TargetPackager` because C includes C++, Node-API has no package job, and oxc, HTTP and archive dependencies would reach `rust2-ffi` and defeat per-target isolation in `sh/dispatch.sh`.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Split the roughly 8,500-line port into two or three landable quests, each validated on `bindings-test.yml` before retiring `package.py`. Rejected one PR because it would switch every consumer and publisher together.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Consolidate into one `rust2-pack` CLI in `ffi/pack/`, with freeze checks under `std`. Rejected a separate `rust2-pack-std` binary so packaging, surface checks and std checks share one release tool.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Prove the git-only freeze's byte identity with committed archive digests verified against fresh builds. Bump any held version whose bytes cannot be proved identical. Rejected rebuilding historical refs to avoid historical toolchain requirements.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Let publishing credentials see packages only as data checked against protected records, with a minimal pinned `central.sh` for signing and upload. Rejected a compiled publisher so credentialed jobs do not execute downloaded build tools.

Decided 2026-12-21 (maintainer, /quest-import): ✅ Fold retaining staged exporter (`rust2-ffi`) and extractor (`rust2-extract`) copies into this quest rather than fixing Python throwaway code (rejected: fixing in `ffi/release/package.py` before the Rust port; closing as speculative).

- Extend the existing `rust2-pack surface` CLI with freeze checks under `rust2-pack std`. Keep Web binding packaging distinct from the Web std ABI check.
- Migrate the `Cargo.toml` workspace member and `[workspace.metadata.release]` check (`rust2-pack std crate --json`), both `-p rust2-pack-cli` builds (`surface` in `xtask/src/ffi.rs` and `api_surface` in `ffi/tests/fixtures.rs`), and `sh/dispatch.sh`'s path map, workspace detection and package lanes together. Update `sh/dispatch.test.py` and `CONTRIBUTING.md`. Exercise `rust2-release plan` and both surface callers before removing the old names.
- In `bindings.yml`, build the locked tool once per runner OS and architecture from the reusable workflow's own repository and SHA, independently of caller source. Resolve that identity before `facts` needs the binary. Use read-only jobs with no publish environment, secrets or OIDC. Pass immutable artifacts scoped to each invocation (API and MoQ share one run), preserve executable permissions and sparse runtime checkouts, and locate the pinned rust2 assets independently of the caller's working directory.
- Move `facts`, tag and first-parent `release-pin` checks, `previous` (latest and compatible `api.json` baselines), `changes`, deterministic archives, `same` and `sizes` with their workflow outputs. Port `web` and `consume-web`, retaining `web-consumer.mjs`. Migrate `xtask/src/ffi.rs`'s `standin-web-package` and `ffi/tests/fixtures.rs`'s `api_web_package` (`std --record`) and `family_web` (packs both Wasm variants directly).
- In the Rust Web packager, replace `ffi/release/package.py`'s direct `cargo build`/`cargo run` helper invocations by staging `rust2-ffi` and `rust2-extract` via `rust2_step::Staged` (`step/src/stage.rs`, following `xtask/src/driver.rs`'s `Driver::build`/`with_extractor` pattern). Keep both staged handles alive through the last callback so subsequent Cargo builds cannot overwrite or remove them, clean up safely on both success and failure, and add a test proving the callback survives deletion or relinking of Cargo's target directory (unlike `ffi/release/test_package.py`, which mocks both commands).
- Move std packaging in both workflows to Rust. In `std.yml` build the tool once from the release SHA for unprivileged Linux jobs. Separate preparation from publication for C/C++, Web/npm, Kotlin, Python, Go and Swift. Keep the release environment, OIDC, write permissions and signing secrets confined to publishers. Preserve registry checks, retries, npm recovery tags and the Central signing step. Leave `std.py`, `test_std.py`, `verify_site.py`, `test_site.py` and `site/` intact.
- Verify the actual npm tarball against the protected checkout's `std/web.{d.ts,json}` inside the publishing job. A record supplied by the build cannot vouch for its own output. Test rejection of an altered package and check what executable code each credentialed step trusts.
- Replace `package.py std --check --release` in `test_package_std`. Keep the check git-only. Refuse a missing ref, ABI mismatch, rollback or a changed package under a held version. Check the C and Swift archives, Python wheel, Kotlin sources and classes JARs, POM and javadoc, the tagged Go tree and its module/page invariants, and the existing `std/web.{d.ts,json}` records. Pin the Kotlin compiler inputs identically in `just ci` and `std.yml` before recording those protected artifacts. Compute fresh output even when the record is unchanged. A Python-era ref without a record must never exempt a held version. Prove byte identity with committed archive digests verified against fresh builds or bump the affected patch before switching encoders. A new version absent from the ref may change freely.
- Test legacy and Rust release refs, including metadata-only drift, stale or missing records, same-version changes and allowed bumps. Preserve the PyPI wheel digest check. Verify the Web fixtures and both `bindings-test.yml` runs with the remaining Python jobs consuming Rust's outputs.

## Closes

- [#2079](https://github.com/kixel-ai/rust2/issues/2079)
