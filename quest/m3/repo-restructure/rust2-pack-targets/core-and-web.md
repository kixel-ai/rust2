# [L] Port shared packaging checks and Web to rust2-pack

## Goal

Port the Web package build, Web consumer, and staged helper infrastructure to `rust2-pack`, reusing the shared checks and archive writer already landed here. Keep std release jobs, native binding builds, and publishers usable while the remaining migration retires the Python Web helpers.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Put the six packagers in `ffi/pack/`. Rejected eight `ffi/<target>/` crates behind `TargetPackager` because C includes C++, Node-API has no package job, and oxc, HTTP and archive dependencies would reach `rust2-ffi` and defeat per-target isolation in `sh/dispatch.sh`.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Split the roughly 8,500-line port into landable quests, each validated on `bindings-test.yml` before retiring `package.py`. Rejected one PR because it would switch every consumer and publisher together.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Consolidate into one `rust2-pack` CLI in `ffi/pack/`, with freeze checks under `std`. Rejected a separate `rust2-pack-std` binary so packaging, surface checks and std checks share one release tool.

Decided 2026-12-21 (maintainer, /quest-import): ✅ Fold retaining staged exporter (`rust2-ffi`) and extractor (`rust2-extract`) copies into this quest rather than fixing Python throwaway code (rejected: fixing in `ffi/release/package.py` before the Rust port; closing as speculative).

Decided 2026-12-22 (maintainer, /quest-import): ✅ Make the port four `[L]` quests, replacing the 2026-12-19 estimate of two or three: this one, [std-releases](/quest/m3/repo-restructure/rust2-pack-targets/std-releases.md), which requires it, [native-targets](/quest/m3/repo-restructure/rust2-pack-targets/native-targets.md), which requires both, then [python-kotlin-retire](/quest/m3/repo-restructure/rust2-pack-targets/python-kotlin-retire.md) (rejected: keeping std releases in this quest; running native-targets alongside std-releases).

Advisor ruling 2026-12-22 (`/quest-review`): split the mixed core and Web implementation. The shared checks (`facts`, `release-pin`, `previous`, `changes`, `same`, `sizes`), the archive writer (`ffi/pack/src/archive.rs`), and `bindings.yml`'s one build of the tool per host landed first, with the Python they replaced deleted. What follows stays in this quest.

- Port `package.py`'s `web` (including `std_package`, which packs the local `@rust2/std` tarball) and `consume-web` (retaining `web-consumer.mjs`), with the same Cargo toolchain, profile, path mapping, licenses, package metadata, and consumer behavior. `web` prints its table through `rust2_pack::checks::sizes`; Python keeps `report_sizes` for `go` and `std --web` until native-targets and std-releases port them.
- Share Cargo metadata, feature selection, reproducible and linked build helpers, and SBOM generation with the std and native-target ports.
- Replace `rust2_ffi`'s direct `cargo build`/`cargo run` helper invocations by staging `rust2-ffi` and `rust2-extract` via `rust2_step::Staged` (`step/src/stage.rs`, following `xtask/src/driver.rs`'s `Driver::build`/`with_extractor` pattern), and add `step/` to `sh/dispatch.sh`'s `package` scope. Preserve the release opt-level override and the toolchain environment. Keep both staged handles alive through the last callback, clean up on both success and failure, and test that the callback survives deletion or relinking of Cargo's target directory (unlike `ffi/release/test_package.py`, which mocks both commands).
- Move the matching `ffi/release/test_package.py` cases into `ffi/pack/`. Migrate `bindings.yml`'s Web jobs, `standin-web-package` (`package` in `xtask/src/ffi.rs`), and `family_web` in `ffi/tests/fixtures.rs`. Leave the `package.py std` calls, including `install_package`'s there, to std-releases. Verify the Web fixtures and both `bindings-test.yml` runs (API fixture and pinned MoQ stand-in).

## Closes

- [#2131](https://github.com/kixel-ai/rust2/issues/2131)
- [#2079](https://github.com/kixel-ai/rust2/issues/2079)
