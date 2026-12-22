# [L] Port shared packaging checks and Web to rust2-pack

## Goal

Run the shared binding release checks and the Web package build and consumer through `rust2-pack`, holding staged copies of the exporter (`rust2-ffi`) and extractor (`rust2-extract`) through the last callback. Keep the std release jobs, native binding builds and publishers usable throughout the migration.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Put the six packagers in `ffi/pack/`. Rejected eight `ffi/<target>/` crates behind `TargetPackager` because C includes C++, Node-API has no package job, and oxc, HTTP and archive dependencies would reach `rust2-ffi` and defeat per-target isolation in `sh/dispatch.sh`.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Split the roughly 8,500-line port into landable quests, each validated on `bindings-test.yml` before retiring `package.py`. Rejected one PR because it would switch every consumer and publisher together.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Consolidate into one `rust2-pack` CLI in `ffi/pack/`, with freeze checks under `std`. Rejected a separate `rust2-pack-std` binary so packaging, surface checks and std checks share one release tool.

Decided 2026-12-21 (maintainer, /quest-import): ✅ Fold retaining staged exporter (`rust2-ffi`) and extractor (`rust2-extract`) copies into this quest rather than fixing Python throwaway code (rejected: fixing in `ffi/release/package.py` before the Rust port; closing as speculative).

Decided 2026-12-22 (maintainer, /quest-import): ✅ Make the port four `[L]` quests, replacing the 2026-12-19 estimate of two or three: this one, [std-releases](/quest/m3/repo-restructure/rust2-pack-targets/std-releases.md), which requires it, [native-targets](/quest/m3/repo-restructure/rust2-pack-targets/native-targets.md), which requires both, then [python-kotlin-retire](/quest/m3/repo-restructure/rust2-pack-targets/python-kotlin-retire.md) (rejected: keeping std releases in this quest; running native-targets alongside std-releases).

- In `.github/workflows/bindings.yml`, build the locked tool once per runner OS and architecture from the reusable workflow's own repository and SHA, independently of caller source. Resolve that identity before `facts` needs the binary. Use read-only jobs with no publish environment, secrets or OIDC. Pass immutable artifacts scoped to each invocation (API and MoQ share one run), preserve executable permissions and sparse runtime checkouts, and locate the pinned rust2 assets independently of the caller's working directory.
- Port `package.py`'s `facts`, `release-pin` (tag and first-parent cut checks), `previous` (latest and compatible `api.json` baselines), `changes`, `same`, `sizes`, `web` (including `std_package`, which packs the local `@rust2/std` tarball) and `consume-web` (retaining `web-consumer.mjs`), preserving workflow outputs. Port the deterministic archive writer `pack` too, which [std-releases](/quest/m3/repo-restructure/rust2-pack-targets/std-releases.md) and [native-targets](/quest/m3/repo-restructure/rust2-pack-targets/native-targets.md) reuse.
- Migrate every `bindings.yml` call of those commands, including `same` and `sizes` in jobs whose packaging stays on Python, `standin-web-package` (`package` in `xtask/src/ffi.rs`), `family_web` in `ffi/tests/fixtures.rs` (packs both Wasm variants directly), and the `same` instructions in `bench/ffi/release-lto.md`. Update `ffi/release/README.md`. Leave the `package.py std` calls, including `install_package`'s in `ffi/tests/fixtures.rs`, to std-releases.
- In the Rust Web packager, replace `rust2_ffi`'s direct `cargo build`/`cargo run` helper invocations by staging `rust2-ffi` and `rust2-extract` via `rust2_step::Staged` (`step/src/stage.rs`, following `xtask/src/driver.rs`'s `Driver::build`/`with_extractor` pattern), and add `step/` to `sh/dispatch.sh`'s `package` scope. Preserve the release opt-level override and the toolchain environment. Keep both staged handles alive through the last callback so subsequent Cargo builds cannot overwrite or remove them, clean up safely on both success and failure, and add a test proving the callback survives deletion or relinking of Cargo's target directory (unlike `ffi/release/test_package.py`, which mocks both commands).
- Move the matching `ffi/release/test_package.py` cases into `ffi/pack/`. Verify the Web fixtures and both `bindings-test.yml` runs (API fixture and pinned MoQ stand-in) with the remaining Python jobs consuming Rust's outputs.

## Closes

- [#2131](https://github.com/kixel-ai/rust2/issues/2131)
- [#2079](https://github.com/kixel-ai/rust2/issues/2079)
