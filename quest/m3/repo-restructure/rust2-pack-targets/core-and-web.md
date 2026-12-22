# [L] Port shared packaging checks and Web to rust2-pack

## Goal

Port the Web package build, Web consumer, and staged helper infrastructure to `rust2-pack`, reusing the shared checks and archive writer already landed here. Keep std release jobs, native binding builds, and publishers usable while the remaining migration retires the Python Web helpers.

## Plan

Decided 2026-12-19 (maintainer, /quest-run): ✅ Put the six packagers in `ffi/pack/`. Rejected eight `ffi/<target>/` crates behind `TargetPackager` because C includes C++, Node-API has no package job, and oxc, HTTP and archive dependencies would reach `rust2-ffi` and defeat per-target isolation in `sh/dispatch.sh`.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Split the roughly 8,500-line port into landable quests, each validated on `bindings-test.yml` before retiring `package.py`. Rejected one PR because it would switch every consumer and publisher together.

Decided 2026-12-19 (maintainer, /quest-run): ✅ Consolidate into one `rust2-pack` CLI in `ffi/pack/`, with freeze checks under `std`. Rejected a separate `rust2-pack-std` binary so packaging, surface checks and std checks share one release tool.

Decided 2026-12-21 (maintainer, /quest-import): ✅ Fold retaining staged exporter (`rust2-ffi`) and extractor (`rust2-extract`) copies into this quest rather than fixing Python throwaway code. Rejected fixing `ffi/release/package.py` before the Rust port.

Decided 2026-12-22 (maintainer, /quest-import): ✅ Make the port four `[L]` quests, replacing the 2026-12-19 estimate of two or three. This quest supplies shared checks and Web, followed by [std-releases](/quest/m3/repo-restructure/rust2-pack-targets/std-releases.md), [native-targets](/quest/m3/repo-restructure/rust2-pack-targets/native-targets.md), and [python-kotlin-retire](/quest/m3/repo-restructure/rust2-pack-targets/python-kotlin-retire.md).

Advisor ruling 2026-12-22 (`/quest-review`): split the mixed core and Web implementation. The shared checks, archive writer, and workflow distribution landed in the implementation PR. The remaining Web, consumer, Cargo build primitives, SBOM, reproducibility, and staged callbacks stay in this quest for the follow-up implementation.

- Port Web packaging and `consume-web`, including the local `@rust2/std` tarball, with the same Cargo toolchain, profile, path mapping, licenses, package metadata, and consumer behavior as Python.
- Share Cargo metadata, feature selection, reproducible and linked build helpers, SBOM generation, and staged `rust2-ffi` and `rust2-extract` handles with std and native-target ports. Keep both staged handles alive through the final callback and test survival of target-directory deletion or relinking.
- Migrate the matching Web, SBOM, reproducibility, feature, and staged-callback contract tests from `ffi/release/test_package.py`, then switch `bindings.yml`, `xtask`, fixtures, and dispatch to Rust only after the real API and MoQ stand-in Web jobs pass.

## Closes

- [#2131](https://github.com/kixel-ai/rust2/issues/2131)
- [#2079](https://github.com/kixel-ai/rust2/issues/2079)
